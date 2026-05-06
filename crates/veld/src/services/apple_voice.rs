use std::collections::BTreeSet;

use time::OffsetDateTime;
use uuid::Uuid;
use vel_core::{
    AppleClientSurface, AppleRequestedOperation, AppleResponseEvidence, AppleResponseMode,
    AppleScheduleEvent, AppleScheduleSnapshot, AppleVoiceIntent,
    AppleVoiceTurnQueuedMutationSummary, AppleVoiceTurnRequest, AppleVoiceTurnResponse,
    DailyLoopPhase, DailyLoopSession, DailyLoopSessionOutcome, DailyLoopSessionState,
    DailyLoopStartMetadata, DailyLoopStartRequest, DailyLoopStartSource, DailyLoopSurface,
    PrivacyClass,
};
use vel_storage::{CaptureInsert, SignalInsert};

use crate::services::nudges::is_retired_nudge;
use crate::{
    errors::AppError,
    services::{
        apple_behavior,
        chat::{
            conversations::{create_conversation, ConversationCreateInput},
            messages::{
                attach_planning_profile_proposal_thread, create_user_message,
                voice_entry_provenance_json, ChatMessageCreateInput, VoiceEntryProvenance,
            },
        },
        client_sync, daily_loop, now,
    },
    state::AppState,
};

const APPLE_CAPTURE_TYPE: &str = "voice_note";

pub async fn apple_voice_turn(
    state: &AppState,
    request: AppleVoiceTurnRequest,
) -> Result<AppleVoiceTurnResponse, AppError> {
    let transcript = request.transcript.trim();
    if transcript.is_empty() {
        return Err(AppError::bad_request("transcript must not be empty"));
    }

    let capture_id = persist_transcript_capture(state, &request, transcript).await?;
    if request.operation == AppleRequestedOperation::Mutation {
        if let Some(response) =
            planning_profile_voice_response(state, &request, capture_id.clone(), transcript).await?
        {
            return Ok(response);
        }
    }
    let intent = request
        .intents
        .first()
        .copied()
        .unwrap_or(AppleVoiceIntent::Capture);
    let thread_id =
        persist_shared_voice_thread_if_needed(state, &request, transcript, intent).await?;

    match intent {
        AppleVoiceIntent::CurrentSchedule => {
            let now = now::get_now(&state.storage, &state.config).await?;
            Ok(schedule_response(
                request.operation,
                capture_id,
                thread_id,
                now,
            ))
        }
        AppleVoiceIntent::MorningBriefing => {
            if transcript.to_ascii_lowercase().contains("standup") {
                return daily_loop_voice_response(
                    state,
                    request.operation,
                    capture_id,
                    thread_id,
                    transcript,
                )
                .await;
            }
            let now = now::get_now(&state.storage, &state.config).await?;
            Ok(wake_briefing_response(
                request.operation,
                capture_id,
                thread_id,
                now,
            ))
        }
        AppleVoiceIntent::ExplainWhy => {
            let now = now::get_now(&state.storage, &state.config).await?;
            Ok(explain_response(
                request.operation,
                capture_id,
                thread_id,
                now,
            ))
        }
        AppleVoiceIntent::NextCommitment => {
            let now = now::get_now(&state.storage, &state.config).await?;
            Ok(next_commitment_response(
                request.operation,
                capture_id,
                thread_id,
                now,
            ))
        }
        AppleVoiceIntent::ActiveNudges => {
            active_nudges_response(&state.storage, request.operation, capture_id, thread_id).await
        }
        AppleVoiceIntent::SnoozeNudge => {
            apply_nudge_snooze(state, request.operation, capture_id, thread_id, transcript).await
        }
        AppleVoiceIntent::CompleteCommitment => {
            apply_commitment_done(state, request.operation, capture_id, thread_id).await
        }
        AppleVoiceIntent::BehaviorSummary => {
            behavior_summary_response(state, request.operation, capture_id, thread_id).await
        }
        AppleVoiceIntent::Capture => Ok(capture_only_response(request.operation, capture_id, None)),
    }
}

async fn planning_profile_voice_response(
    state: &AppState,
    request: &AppleVoiceTurnRequest,
    capture_id: vel_core::CaptureId,
    transcript: &str,
) -> Result<Option<AppleVoiceTurnResponse>, AppError> {
    let Some(mut proposal) = crate::services::planning_profile::staged_edit_proposal_from_text(
        transcript,
        vel_core::PlanningProfileSurface::Voice,
    ) else {
        return Ok(None);
    };

    let voice_provenance = VoiceEntryProvenance {
        surface: Some(surface_source_device(request.surface).to_string()),
        source_device: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.source_device.clone())
            .or_else(|| Some(surface_source_device(request.surface).to_string())),
        locale: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.locale.clone()),
        transcript_origin: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.transcript_origin.clone()),
        recorded_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.recorded_at),
        offline_captured_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.offline_captured_at),
        queued_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.queued_at),
    };

    let conversation = create_conversation(
        state,
        ConversationCreateInput {
            title: Some(format!("Planning profile: {}", proposal.summary)),
            kind: "general".to_string(),
        },
    )
    .await?;
    let user_message = create_user_message(
        state,
        conversation.id.as_ref(),
        &ChatMessageCreateInput {
            role: "user".to_string(),
            kind: "text".to_string(),
            content: serde_json::json!({
                "text": transcript,
                "entry_route": "threads",
                "input_mode": "voice",
                "voice_provenance": voice_entry_provenance_json(&voice_provenance),
                "surface": surface_source_device(request.surface),
                "planning_profile_proposal": serde_json::to_value(&proposal).unwrap_or_else(|_| serde_json::json!({})),
            }),
        },
    )
    .await?;
    attach_planning_profile_proposal_thread(state, &user_message, &mut proposal).await?;

    Ok(Some(AppleVoiceTurnResponse {
        operation: request.operation,
        mode: AppleResponseMode::Confirmation,
        summary: proposal.summary.clone(),
        capture_id: Some(capture_id),
        thread_id: proposal.thread_id.clone(),
        reasons: vec![
            "Planning-profile edits stay staged and require explicit confirmation.".to_string(),
            "Longer follow-through continues through the shared Threads lane.".to_string(),
        ],
        evidence: vec![AppleResponseEvidence {
            kind: "planning_profile_proposal".to_string(),
            label: "Staged planning-profile edit".to_string(),
            detail: proposal.summary.clone(),
            source_id: proposal.thread_id.clone(),
        }],
        queued_mutation: Some(AppleVoiceTurnQueuedMutationSummary {
            mutation_kind: "planning_profile_edit".to_string(),
            queued: true,
            summary: proposal.summary,
            action_reference_id: proposal.thread_id,
        }),
        schedule: None,
        behavior_summary: None,
    }))
}

async fn daily_loop_voice_response(
    state: &AppState,
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    transcript: &str,
) -> Result<AppleVoiceTurnResponse, AppError> {
    let phase = requested_daily_loop_phase(transcript);
    let session_date = daily_loop_session_date();
    let session = if transcript.to_ascii_lowercase().contains("resume") {
        if let Some(active) =
            daily_loop::get_active_session(&state.storage, &session_date, phase).await?
        {
            active
        } else {
            start_daily_loop_for_apple(state, &session_date, phase).await?
        }
    } else {
        start_daily_loop_for_apple(state, &session_date, phase).await?
    };

    Ok(apple_daily_loop_response(
        operation, capture_id, thread_id, session,
    ))
}

async fn start_daily_loop_for_apple(
    state: &AppState,
    session_date: &str,
    phase: DailyLoopPhase,
) -> Result<DailyLoopSession, AppError> {
    daily_loop::start_session(
        &state.storage,
        &state.config,
        DailyLoopStartRequest {
            phase,
            session_date: session_date.to_string(),
            start: DailyLoopStartMetadata {
                source: DailyLoopStartSource::Manual,
                surface: DailyLoopSurface::AppleVoice,
            },
        },
    )
    .await
}

async fn persist_transcript_capture(
    state: &AppState,
    request: &AppleVoiceTurnRequest,
    transcript: &str,
) -> Result<vel_core::CaptureId, AppError> {
    let source_device = request
        .provenance
        .as_ref()
        .and_then(|provenance| provenance.source_device.clone())
        .or_else(|| Some(surface_source_device(request.surface).to_string()));
    let capture_id = state
        .storage
        .insert_capture(CaptureInsert {
            content_text: transcript.to_string(),
            capture_type: APPLE_CAPTURE_TYPE.to_string(),
            source_device,
            privacy_class: PrivacyClass::Private,
        })
        .await?;

    let voice_provenance = VoiceEntryProvenance {
        surface: Some(surface_source_device(request.surface).to_string()),
        source_device: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.source_device.clone())
            .or_else(|| Some(surface_source_device(request.surface).to_string())),
        locale: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.locale.clone()),
        transcript_origin: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.transcript_origin.clone()),
        recorded_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.recorded_at),
        offline_captured_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.offline_captured_at),
        queued_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.queued_at),
    };
    let payload_json = serde_json::json!({
        "capture_id": capture_id.to_string(),
        "transcript": transcript,
        "surface": surface_source_device(request.surface),
        "operation": format!("{:?}", request.operation).to_lowercase(),
        "intents": request
            .intents
            .iter()
            .map(intent_token)
            .collect::<Vec<_>>(),
        "provenance": voice_entry_provenance_json(&voice_provenance),
    });
    let _ = state
        .storage
        .insert_signal(SignalInsert {
            signal_type: "capture_created".to_string(),
            source: "vel".to_string(),
            source_ref: Some(capture_id.to_string()),
            timestamp: OffsetDateTime::now_utc().unix_timestamp(),
            payload_json: Some(payload_json),
        })
        .await;

    Ok(capture_id)
}

async fn persist_shared_voice_thread_if_needed(
    state: &AppState,
    request: &AppleVoiceTurnRequest,
    transcript: &str,
    intent: AppleVoiceIntent,
) -> Result<Option<String>, AppError> {
    if !should_persist_shared_voice_thread(request.operation, intent) {
        return Ok(None);
    }

    let voice_provenance = VoiceEntryProvenance {
        surface: Some(surface_source_device(request.surface).to_string()),
        source_device: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.source_device.clone())
            .or_else(|| Some(surface_source_device(request.surface).to_string())),
        locale: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.locale.clone()),
        transcript_origin: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.transcript_origin.clone()),
        recorded_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.recorded_at),
        offline_captured_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.offline_captured_at),
        queued_at: request
            .provenance
            .as_ref()
            .and_then(|provenance| provenance.queued_at),
    };

    let conversation = create_conversation(
        state,
        ConversationCreateInput {
            title: Some(apple_voice_thread_title(transcript)),
            kind: "general".to_string(),
        },
    )
    .await?;

    create_user_message(
        state,
        conversation.id.as_ref(),
        &ChatMessageCreateInput {
            role: "user".to_string(),
            kind: "text".to_string(),
            content: serde_json::json!({
                "text": transcript,
                "entry_route": "threads",
                "input_mode": "voice",
                "voice_provenance": voice_entry_provenance_json(&voice_provenance),
                "surface": surface_source_device(request.surface),
                "apple_intent": intent_token(&intent),
            }),
        },
    )
    .await?;

    Ok(Some(conversation.id.as_ref().to_string()))
}

fn should_persist_shared_voice_thread(
    operation: AppleRequestedOperation,
    intent: AppleVoiceIntent,
) -> bool {
    match operation {
        AppleRequestedOperation::CaptureOnly => false,
        AppleRequestedOperation::QueryOnly
        | AppleRequestedOperation::CaptureAndQuery
        | AppleRequestedOperation::Mutation => intent != AppleVoiceIntent::Capture,
    }
}

fn apple_voice_thread_title(transcript: &str) -> String {
    let trimmed = transcript.trim();
    let mut title = trimmed
        .split_whitespace()
        .take(8)
        .collect::<Vec<_>>()
        .join(" ");
    if title.is_empty() {
        title = "Apple voice".to_string();
    }
    if trimmed.split_whitespace().count() > 8 {
        title.push('…');
    }
    title
}

fn schedule_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    now: now::NowOutput,
) -> AppleVoiceTurnResponse {
    let schedule = schedule_snapshot(&now);
    let summary = schedule
        .next_event
        .as_ref()
        .map(|event| format!("Next up: {}.", event.title))
        .or_else(|| schedule.focus_summary.clone())
        .unwrap_or_else(|| "No upcoming events are on the backend schedule.".to_string());
    let mut evidence = Vec::new();
    if let Some(event) = schedule.next_event.as_ref() {
        evidence.push(AppleResponseEvidence {
            kind: "calendar_event".to_string(),
            label: event.title.clone(),
            detail: describe_schedule_event(event),
            source_id: Some(format!("calendar:{}:{}", event.title, event.start_ts)),
        });
    } else if let Some(empty) = now.schedule.empty_message.as_ref() {
        evidence.push(AppleResponseEvidence {
            kind: "now_snapshot".to_string(),
            label: "No upcoming schedule items".to_string(),
            detail: empty.clone(),
            source_id: None,
        });
    }

    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::SpokenSummary,
        summary,
        capture_id: Some(capture_id),
        thread_id,
        reasons: non_empty_reasons(
            schedule.reasons.clone(),
            "Schedule answers come from backend /v1/now state.".to_string(),
        ),
        evidence,
        queued_mutation: None,
        schedule: Some(schedule),
        behavior_summary: None,
    }
}

fn explain_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    now: now::NowOutput,
) -> AppleVoiceTurnResponse {
    let mut reasons = now.reasons.clone();
    if reasons.is_empty() {
        reasons = now.attention.reasons.clone();
    }
    if reasons.is_empty() {
        reasons.push("No current-context reasons are available yet.".to_string());
    }

    let mut evidence = Vec::new();
    if let Some(commitment) = now.tasks.next_commitment.as_ref() {
        evidence.push(AppleResponseEvidence {
            kind: "commitment".to_string(),
            label: commitment.text.clone(),
            detail: "Current backend next-commitment candidate.".to_string(),
            source_id: Some(commitment.id.clone()),
        });
    }
    if let Some(event) = now.schedule.next_event.as_ref() {
        evidence.push(AppleResponseEvidence {
            kind: "calendar_event".to_string(),
            label: event.title.clone(),
            detail: describe_schedule_event_from_now(event),
            source_id: Some(format!("calendar:{}:{}", event.title, event.start_ts)),
        });
    }
    if evidence.is_empty() {
        evidence.push(AppleResponseEvidence {
            kind: "current_context".to_string(),
            label: "Current backend context".to_string(),
            detail: "Reasons were derived from the persisted current context snapshot.".to_string(),
            source_id: None,
        });
    }

    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::SpokenSummary,
        summary: reasons.join(" "),
        capture_id: Some(capture_id),
        thread_id,
        reasons,
        evidence,
        queued_mutation: None,
        schedule: Some(schedule_snapshot(&now)),
        behavior_summary: None,
    }
}

fn wake_briefing_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    now: now::NowOutput,
) -> AppleVoiceTurnResponse {
    let schedule = schedule_snapshot(&now);
    let meeting_count = schedule.upcoming_events.len();
    let overdue_count = overdue_task_count(&now);
    let meeting_line = meeting_summary_line(&schedule);
    let overdue_line = overdue_summary_line(overdue_count);
    let weather_line = weather_summary_line(&now);

    let summary = format!(
        "Good morning. {} {} {}",
        meeting_line, overdue_line, weather_line
    );

    let mut evidence = vec![
        AppleResponseEvidence {
            kind: "calendar_summary".to_string(),
            label: "Meetings today".to_string(),
            detail: format!("{} meeting(s) in backend Now.", meeting_count),
            source_id: None,
        },
        AppleResponseEvidence {
            kind: "overdue_summary".to_string(),
            label: "Overdue items".to_string(),
            detail: format!(
                "{} overdue item(s) in backend Now task lanes.",
                overdue_count
            ),
            source_id: None,
        },
        AppleResponseEvidence {
            kind: "weather_summary".to_string(),
            label: "Weather".to_string(),
            detail: weather_line.clone(),
            source_id: None,
        },
    ];
    if let Some(event) = schedule.next_event.as_ref() {
        evidence.push(AppleResponseEvidence {
            kind: "calendar_event".to_string(),
            label: event.title.clone(),
            detail: describe_schedule_event(event),
            source_id: Some(format!("calendar:{}:{}", event.title, event.start_ts)),
        });
    }

    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::SpokenSummary,
        summary,
        capture_id: Some(capture_id),
        thread_id,
        reasons: vec![
            "Wake briefing is composed from backend /v1/now state.".to_string(),
            "Weather is only spoken when a backend weather source exists.".to_string(),
        ],
        evidence,
        queued_mutation: None,
        schedule: Some(schedule),
        behavior_summary: None,
    }
}

fn next_commitment_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    now: now::NowOutput,
) -> AppleVoiceTurnResponse {
    let mut evidence = Vec::new();
    let (summary, reasons) = if let Some(commitment) = now.tasks.next_commitment.as_ref() {
        evidence.push(AppleResponseEvidence {
            kind: "commitment".to_string(),
            label: commitment.text.clone(),
            detail: "Selected from the backend Now task snapshot.".to_string(),
            source_id: Some(commitment.id.clone()),
        });
        (
            format!("Next commitment: {}.", commitment.text),
            vec!["The backend Now snapshot selected this next commitment.".to_string()],
        )
    } else {
        (
            "There is no next commitment in backend state right now.".to_string(),
            vec!["No next commitment is set in the persisted current context.".to_string()],
        )
    };

    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::SpokenSummary,
        summary,
        capture_id: Some(capture_id),
        thread_id,
        reasons,
        evidence,
        queued_mutation: None,
        schedule: Some(schedule_snapshot(&now)),
        behavior_summary: None,
    }
}

fn apple_daily_loop_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    session: DailyLoopSession,
) -> AppleVoiceTurnResponse {
    let (summary, mut reasons, mut evidence) = describe_daily_loop_session(&session);
    reasons.push(
        "Apple voice delegated this request to the shared daily-loop session engine.".to_string(),
    );

    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::SpokenSummary,
        summary,
        capture_id: Some(capture_id),
        thread_id,
        reasons: non_empty_reasons(
            reasons,
            "Daily-loop answers come from the backend session authority.".to_string(),
        ),
        evidence: {
            if evidence.is_empty() {
                evidence.push(AppleResponseEvidence {
                    kind: "daily_loop_session".to_string(),
                    label: format!("{:?}", session.phase).to_lowercase(),
                    detail: "Apple voice is rendering the shared daily-loop session state."
                        .to_string(),
                    source_id: Some(session.id.to_string()),
                });
            }
            evidence
        },
        queued_mutation: None,
        schedule: None,
        behavior_summary: None,
    }
}

async fn active_nudges_response(
    storage: &vel_storage::Storage,
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
) -> Result<AppleVoiceTurnResponse, AppError> {
    let nudges = storage
        .list_nudges(Some("active"), 10)
        .await?
        .into_iter()
        .filter(|nudge| !is_retired_nudge(nudge))
        .take(5)
        .collect::<Vec<_>>();
    let mut evidence = nudges
        .iter()
        .map(|nudge| AppleResponseEvidence {
            kind: "nudge".to_string(),
            label: nudge.message.clone(),
            detail: format!("{} nudge at {} level", nudge.nudge_type, nudge.level),
            source_id: Some(nudge.nudge_id.clone()),
        })
        .collect::<Vec<_>>();
    if evidence.is_empty() {
        evidence.push(AppleResponseEvidence {
            kind: "nudge".to_string(),
            label: "No active nudges".to_string(),
            detail: "The backend nudge queue is currently clear.".to_string(),
            source_id: None,
        });
    }

    Ok(AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::Card,
        summary: if let Some(nudge) = nudges.first() {
            format!("Top nudge: {}.", nudge.message)
        } else {
            "There are no active nudges right now.".to_string()
        },
        capture_id: Some(capture_id),
        thread_id,
        reasons: vec!["Active nudges were read from backend persisted nudge state.".to_string()],
        evidence,
        queued_mutation: None,
        schedule: None,
        behavior_summary: None,
    })
}

async fn behavior_summary_response(
    state: &AppState,
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
) -> Result<AppleVoiceTurnResponse, AppError> {
    let summary = apple_behavior::get_summary(&state.storage, &state.config)
        .await?
        .ok_or_else(|| AppError::not_found("apple behavior summary is not available"))?;
    let evidence = summary
        .metrics
        .iter()
        .map(|metric| AppleResponseEvidence {
            kind: "health_metric".to_string(),
            label: metric.display_label.clone(),
            detail: metric.reasons.join(" "),
            source_id: None,
        })
        .collect::<Vec<_>>();

    Ok(AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::SpokenSummary,
        summary: summary.headline.clone(),
        capture_id: Some(capture_id),
        thread_id,
        reasons: summary.reasons.clone(),
        evidence,
        queued_mutation: None,
        schedule: None,
        behavior_summary: Some(summary),
    })
}

async fn apply_nudge_snooze(
    state: &AppState,
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    transcript: &str,
) -> Result<AppleVoiceTurnResponse, AppError> {
    let active_nudges = state
        .storage
        .list_nudges(Some("active"), 10)
        .await?
        .into_iter()
        .filter(|nudge| !is_retired_nudge(nudge))
        .take(5)
        .collect::<Vec<_>>();
    if active_nudges.len() != 1 {
        return Ok(ambiguous_action_response(
            operation,
            capture_id,
            thread_id,
            "Stored the transcript, but I could not safely choose which nudge to snooze."
                .to_string(),
        ));
    }

    let target = &active_nudges[0];
    let minutes = parse_snooze_minutes(transcript).unwrap_or(10);
    let result = client_sync::apply_client_actions(
        state,
        vec![client_sync::ClientAction {
            action_id: Some(format!("apple_voice_{}", Uuid::new_v4().simple())),
            action_type: client_sync::ClientActionKind::NudgeSnooze,
            target_id: Some(target.nudge_id.clone()),
            text: None,
            minutes: Some(minutes),
            payload: None,
        }],
    )
    .await?;
    let applied = result.results.first().ok_or_else(|| {
        AppError::internal("apple voice nudge snooze did not return an action result")
    })?;
    let queued = applied.status != "applied";

    Ok(AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::Confirmation,
        summary: if queued {
            format!("Queued a {} minute snooze for {}.", minutes, target.message)
        } else {
            format!(
                "Applied a {} minute snooze for {}.",
                minutes, target.message
            )
        },
        capture_id: Some(capture_id),
        thread_id,
        reasons: vec![
            "Low-risk Apple voice mutations reuse the existing sync action path.".to_string(),
        ],
        evidence: vec![AppleResponseEvidence {
            kind: "nudge".to_string(),
            label: target.message.clone(),
            detail: format!("Resolved against persisted nudge {}", target.nudge_id),
            source_id: Some(target.nudge_id.clone()),
        }],
        queued_mutation: Some(AppleVoiceTurnQueuedMutationSummary {
            mutation_kind: "nudge_snooze".to_string(),
            queued,
            summary: applied.message.clone(),
            action_reference_id: Some(target.nudge_id.clone()),
        }),
        schedule: None,
        behavior_summary: None,
    })
}

async fn apply_commitment_done(
    state: &AppState,
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
) -> Result<AppleVoiceTurnResponse, AppError> {
    let now = now::get_now(&state.storage, &state.config).await?;
    let Some(commitment) = now.tasks.next_commitment else {
        return Ok(ambiguous_action_response(
            operation,
            capture_id,
            thread_id,
            "Stored the transcript, but there is no backend next commitment to complete."
                .to_string(),
        ));
    };
    let result = client_sync::apply_client_actions(
        state,
        vec![client_sync::ClientAction {
            action_id: Some(format!("apple_voice_{}", Uuid::new_v4().simple())),
            action_type: client_sync::ClientActionKind::CommitmentDone,
            target_id: Some(commitment.id.clone()),
            text: None,
            minutes: None,
            payload: None,
        }],
    )
    .await?;
    let applied = result.results.first().ok_or_else(|| {
        AppError::internal("apple voice commitment completion did not return an action result")
    })?;
    let queued = applied.status != "applied";

    Ok(AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::Confirmation,
        summary: if queued {
            format!("Queued completion for {}.", commitment.text)
        } else {
            format!("Applied completion for {}.", commitment.text)
        },
        capture_id: Some(capture_id),
        thread_id,
        reasons: vec![
            "Low-risk Apple voice mutations reuse the existing sync action path.".to_string(),
        ],
        evidence: vec![AppleResponseEvidence {
            kind: "commitment".to_string(),
            label: commitment.text.clone(),
            detail: "Resolved against the backend next commitment.".to_string(),
            source_id: Some(commitment.id.clone()),
        }],
        queued_mutation: Some(AppleVoiceTurnQueuedMutationSummary {
            mutation_kind: "commitment_done".to_string(),
            queued,
            summary: applied.message.clone(),
            action_reference_id: Some(commitment.id),
        }),
        schedule: None,
        behavior_summary: None,
    })
}

fn capture_only_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
) -> AppleVoiceTurnResponse {
    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::Confirmation,
        summary: "Transcript stored as backend capture provenance.".to_string(),
        capture_id: Some(capture_id),
        thread_id,
        reasons: vec!["No backend query or safe action was requested.".to_string()],
        evidence: vec![AppleResponseEvidence {
            kind: "capture".to_string(),
            label: "Transcript capture persisted".to_string(),
            detail: "Apple voice input was stored before any reply path.".to_string(),
            source_id: None,
        }],
        queued_mutation: None,
        schedule: None,
        behavior_summary: None,
    }
}

fn ambiguous_action_response(
    operation: AppleRequestedOperation,
    capture_id: vel_core::CaptureId,
    thread_id: Option<String>,
    summary: String,
) -> AppleVoiceTurnResponse {
    AppleVoiceTurnResponse {
        operation,
        mode: AppleResponseMode::ClarificationRequired,
        summary,
        capture_id: Some(capture_id),
        thread_id,
        reasons: vec![
            "Unsupported or ambiguous Apple voice actions fail closed after transcript capture."
                .to_string(),
        ],
        evidence: vec![AppleResponseEvidence {
            kind: "capture".to_string(),
            label: "Transcript capture persisted".to_string(),
            detail: "No mutation was applied without a safe backend target.".to_string(),
            source_id: None,
        }],
        queued_mutation: None,
        schedule: None,
        behavior_summary: None,
    }
}

fn meeting_summary_line(schedule: &AppleScheduleSnapshot) -> String {
    match (schedule.upcoming_events.len(), schedule.next_event.as_ref()) {
        (0, _) => "You have no meetings on the backend schedule today.".to_string(),
        (1, Some(event)) => format!("You have one meeting today; next is {}.", event.title),
        (count, Some(event)) => format!(
            "You have {} meetings today; next is {}.",
            count, event.title
        ),
        (count, None) => format!("You have {} meetings on the backend schedule today.", count),
    }
}

fn overdue_summary_line(overdue_count: usize) -> String {
    match overdue_count {
        0 => "You have no overdue items in Now.".to_string(),
        1 => "You have one overdue item.".to_string(),
        count => format!("You have {} overdue items.", count),
    }
}

fn weather_summary_line(_now: &now::NowOutput) -> String {
    "Weather is not configured in Vel yet.".to_string()
}

fn overdue_task_count(now: &now::NowOutput) -> usize {
    let Some(task_lane) = now.task_lane.as_ref() else {
        return 0;
    };
    let mut seen = BTreeSet::new();
    task_lane
        .active
        .iter()
        .chain(task_lane.pending.iter())
        .chain(task_lane.active_items.iter())
        .chain(task_lane.next_up.iter())
        .chain(task_lane.inbox.iter())
        .chain(task_lane.if_time_allows.iter())
        .chain(task_lane.completed.iter())
        .chain(task_lane.recent_completed.iter())
        .filter(|item| item.is_overdue && seen.insert(item.id.clone()))
        .count()
}

fn schedule_snapshot(now: &now::NowOutput) -> AppleScheduleSnapshot {
    AppleScheduleSnapshot {
        generated_at: now.computed_at,
        timezone: now.timezone.clone(),
        focus_summary: now
            .tasks
            .next_commitment
            .as_ref()
            .map(|task| format!("Next commitment: {}", task.text)),
        next_event: now
            .schedule
            .next_event
            .as_ref()
            .map(|event| AppleScheduleEvent {
                title: event.title.clone(),
                start_ts: event.start_ts,
                end_ts: event.end_ts,
                location: event.location.clone(),
                leave_by_ts: event.leave_by_ts,
            }),
        upcoming_events: now
            .schedule
            .upcoming_events
            .iter()
            .map(|event| AppleScheduleEvent {
                title: event.title.clone(),
                start_ts: event.start_ts,
                end_ts: event.end_ts,
                location: event.location.clone(),
                leave_by_ts: event.leave_by_ts,
            })
            .collect(),
        reasons: non_empty_reasons(
            now.reasons.clone(),
            "Apple schedule answers are derived from backend Now output.".to_string(),
        ),
    }
}

fn non_empty_reasons(mut reasons: Vec<String>, fallback: String) -> Vec<String> {
    if reasons.is_empty() {
        reasons.push(fallback);
    }
    reasons
}

fn describe_schedule_event(event: &AppleScheduleEvent) -> String {
    match &event.location {
        Some(location) => format!("Starts at {} in {}", event.start_ts, location),
        None => format!("Starts at {}", event.start_ts),
    }
}

fn describe_schedule_event_from_now(event: &now::NowEventOutput) -> String {
    match &event.location {
        Some(location) => format!("Starts at {} in {}", event.start_ts, location),
        None => format!("Starts at {}", event.start_ts),
    }
}

fn parse_snooze_minutes(transcript: &str) -> Option<u32> {
    for token in transcript
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-')
        .filter(|token| !token.is_empty())
    {
        if let Ok(minutes) = token.parse::<u32>() {
            return Some(minutes);
        }
        let normalized = token.to_ascii_lowercase();
        let minutes = match normalized.as_str() {
            "one" => Some(1),
            "two" => Some(2),
            "three" => Some(3),
            "four" => Some(4),
            "five" => Some(5),
            "six" => Some(6),
            "seven" => Some(7),
            "eight" => Some(8),
            "nine" => Some(9),
            "ten" => Some(10),
            "fifteen" => Some(15),
            "twenty" => Some(20),
            "thirty" => Some(30),
            "forty" => Some(40),
            "forty-five" | "fortyfive" => Some(45),
            "fifty" => Some(50),
            "sixty" => Some(60),
            _ => None,
        };
        if minutes.is_some() {
            return minutes;
        }
    }
    None
}

fn surface_source_device(surface: AppleClientSurface) -> &'static str {
    match surface {
        AppleClientSurface::IosVoice => "apple_ios_voice",
        AppleClientSurface::IosCapture => "apple_ios_capture",
        AppleClientSurface::WatchBriefing => "apple_watch_briefing",
        AppleClientSurface::WatchQuickAction => "apple_watch_quick_action",
        AppleClientSurface::MacContext => "apple_mac_context",
    }
}

fn intent_token(intent: &AppleVoiceIntent) -> &'static str {
    match intent {
        AppleVoiceIntent::Capture => "capture",
        AppleVoiceIntent::MorningBriefing => "morning_briefing",
        AppleVoiceIntent::CurrentSchedule => "current_schedule",
        AppleVoiceIntent::NextCommitment => "next_commitment",
        AppleVoiceIntent::ActiveNudges => "active_nudges",
        AppleVoiceIntent::ExplainWhy => "explain_why",
        AppleVoiceIntent::BehaviorSummary => "behavior_summary",
        AppleVoiceIntent::CompleteCommitment => "complete_commitment",
        AppleVoiceIntent::SnoozeNudge => "snooze_nudge",
    }
}

fn requested_daily_loop_phase(transcript: &str) -> DailyLoopPhase {
    let normalized = transcript.to_ascii_lowercase();
    if normalized.contains("standup") {
        DailyLoopPhase::Standup
    } else {
        DailyLoopPhase::MorningOverview
    }
}

fn daily_loop_session_date() -> String {
    let now = OffsetDateTime::now_utc().date();
    format!(
        "{:04}-{:02}-{:02}",
        now.year(),
        u8::from(now.month()),
        now.day()
    )
}

fn describe_daily_loop_session(
    session: &DailyLoopSession,
) -> (String, Vec<String>, Vec<AppleResponseEvidence>) {
    match (
        &session.phase,
        &session.state,
        &session.outcome,
        session.current_prompt.as_ref(),
    ) {
        (
            DailyLoopPhase::MorningOverview,
            DailyLoopSessionState::MorningOverview(state),
            _,
            Some(prompt),
        ) => {
            let mut evidence = state
                .friction_callouts
                .iter()
                .take(2)
                .map(|callout| AppleResponseEvidence {
                    kind: "morning_friction".to_string(),
                    label: callout.label.clone(),
                    detail: callout.detail.clone(),
                    source_id: Some(session.id.to_string()),
                })
                .collect::<Vec<_>>();
            evidence.push(AppleResponseEvidence {
                kind: "daily_loop_prompt".to_string(),
                label: format!("Question {}", prompt.ordinal),
                detail: prompt.text.clone(),
                source_id: Some(prompt.prompt_id.clone()),
            });
            (
                format!("Morning overview ready. {} {}", state.snapshot, prompt.text),
                vec![
                    "Morning overview stays passive and captures intent signals only.".to_string(),
                    format!("Session {} is waiting for the next response.", session.id),
                ],
                evidence,
            )
        }
        (
            DailyLoopPhase::MorningOverview,
            DailyLoopSessionState::MorningOverview(_),
            Some(DailyLoopSessionOutcome::MorningOverview { signals, .. }),
            _,
        ) => (
            if signals.is_empty() {
                "Morning overview completed without new intent signals.".to_string()
            } else {
                format!(
                    "Morning overview completed. {}",
                    signals
                        .iter()
                        .take(2)
                        .map(morning_signal_text)
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            },
            vec!["Morning overview is complete and did not create commitments.".to_string()],
            signals
                .iter()
                .take(2)
                .map(|signal| AppleResponseEvidence {
                    kind: "morning_signal".to_string(),
                    label: "Morning signal".to_string(),
                    detail: morning_signal_text(signal).to_string(),
                    source_id: Some(session.id.to_string()),
                })
                .collect(),
        ),
        (DailyLoopPhase::Standup, DailyLoopSessionState::Standup(state), _, Some(prompt)) => (
            format!(
                "Standup is active. {} {}",
                standup_summary_prefix(state),
                prompt.text
            ),
            vec![
                "Standup uses the same backend session-turn flow as CLI and web.".to_string(),
                "Apple is not selecting commitments locally.".to_string(),
            ],
            state
                .commitments
                .iter()
                .take(3)
                .map(|commitment| AppleResponseEvidence {
                    kind: "daily_commitment".to_string(),
                    label: commitment.title.clone(),
                    detail: format!("Current {:?} commitment candidate.", commitment.bucket)
                        .to_lowercase(),
                    source_id: commitment.source_ref.clone(),
                })
                .collect(),
        ),
        (
            DailyLoopPhase::Standup,
            DailyLoopSessionState::Standup(_),
            Some(DailyLoopSessionOutcome::Standup(outcome)),
            _,
        ) => (
            if outcome.commitments.is_empty() {
                "Standup completed without saving any commitments.".to_string()
            } else {
                format!(
                    "Standup saved {} commitment(s): {}.",
                    outcome.commitments.len(),
                    outcome
                        .commitments
                        .iter()
                        .map(|commitment| commitment.title.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            },
            vec![
                "Standup writes persisted daily commitments through the shared backend engine."
                    .to_string(),
            ],
            outcome
                .commitments
                .iter()
                .take(3)
                .map(|commitment| AppleResponseEvidence {
                    kind: "daily_commitment".to_string(),
                    label: commitment.title.clone(),
                    detail: format!("{:?}", commitment.bucket).to_lowercase(),
                    source_id: commitment.source_ref.clone(),
                })
                .collect(),
        ),
        _ => (
            "Daily loop session is available.".to_string(),
            vec!["Apple voice resumed an existing backend session.".to_string()],
            Vec::new(),
        ),
    }
}

fn standup_summary_prefix(state: &vel_core::DailyStandupOutcome) -> String {
    if state.commitments.is_empty() {
        "No commitments are locked yet.".to_string()
    } else {
        format!(
            "{} commitment candidate(s) are already in scope.",
            state.commitments.len()
        )
    }
}

fn morning_signal_text(signal: &vel_core::MorningIntentSignal) -> &str {
    match signal {
        vel_core::MorningIntentSignal::MustDoHint { text }
        | vel_core::MorningIntentSignal::FocusIntent { text }
        | vel_core::MorningIntentSignal::MeetingDoubt { text } => text,
    }
}
