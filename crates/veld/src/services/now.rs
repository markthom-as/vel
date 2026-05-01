use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use std::collections::{HashMap, HashSet};
use time::OffsetDateTime;
use vel_config::{AppConfig, NowCountDisplayMode, NowTitleMode};
use vel_core::{
    normalize_risk_level, ActionItem, ActionKind, AppleBehaviorSummary, CheckInCard, Commitment,
    CommitmentStatus, CurrentContextReflowStatus, CurrentContextV1, ReflowCard, ReflowSeverity,
    ReviewSnapshot, WritebackOperationKind, WritebackOperationRecord, WritebackStatus,
};
use vel_storage::{SignalRecord, Storage};

use crate::services::nudges::is_commitment_action_item;
use crate::{errors::AppError, services::integrations, state::AppState};

mod builders;
mod calendar;
mod freshness;
mod labels;
mod output;
mod tasks;
#[cfg(test)]
mod tests;
mod trust;

use builders::*;
use calendar::*;
use freshness::*;
use labels::*;
pub use output::*;
use tasks::*;
use trust::*;

pub async fn get_now(storage: &Storage, config: &AppConfig) -> Result<NowOutput, AppError> {
    get_now_internal(storage, config, None).await
}

pub async fn get_now_with_state(state: &AppState) -> Result<NowOutput, AppError> {
    get_now_internal(&state.storage, &state.config, Some(state)).await
}

pub async fn reschedule_calendar_event(
    state: &AppState,
    event_id: &str,
    calendar_id: Option<&str>,
    start_ts: i64,
    end_ts: Option<i64>,
) -> Result<NowOutput, AppError> {
    let event_id = event_id.trim();
    if event_id.is_empty() {
        return Err(AppError::bad_request("event_id must not be empty"));
    }
    if let Some(end_ts) = end_ts {
        if end_ts <= start_ts {
            return Err(AppError::bad_request(
                "end_ts must be greater than start_ts",
            ));
        }
    }

    let mut settings = load_calendar_override_settings(&state.storage).await?;
    let updated_at = OffsetDateTime::now_utc().unix_timestamp();
    let calendar_id = calendar_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    if let Some(existing) = settings.overrides.iter_mut().find(|record| {
        record.event_id == event_id && record.calendar_id.as_deref() == calendar_id.as_deref()
    }) {
        existing.start_ts = start_ts;
        existing.end_ts = end_ts;
        existing.updated_at = updated_at;
    } else {
        settings.overrides.push(CalendarOverrideRecord {
            event_id: event_id.to_string(),
            calendar_id,
            start_ts,
            end_ts,
            updated_at,
        });
    }

    save_calendar_override_settings(&state.storage, &settings).await?;
    get_now_internal(&state.storage, &state.config, Some(state)).await
}

async fn get_now_internal(
    storage: &Storage,
    config: &AppConfig,
    state: Option<&AppState>,
) -> Result<NowOutput, AppError> {
    let wall_now = OffsetDateTime::now_utc();
    let wall_now_ts = wall_now.unix_timestamp();
    let timezone = crate::services::timezone::resolve_timezone(storage).await?;
    let stored_context = storage.get_current_context().await?;
    let now = stored_context
        .as_ref()
        .and_then(|(computed_at, _)| OffsetDateTime::from_unix_timestamp(*computed_at).ok())
        .unwrap_or(wall_now);
    let now_ts = now.unix_timestamp();
    let current_day = crate::services::timezone::current_day_window(&timezone, now)?;
    let check_in = crate::services::check_in::get_current_check_in(storage, &timezone).await?;
    let apple_behavior_summary =
        crate::services::apple_behavior::get_summary(storage, config).await?;
    let recent_watch_signals =
        crate::services::apple_behavior::recent_watch_signal_summaries(storage).await?;
    let action_queue = crate::services::operator_queue::build_action_items(storage, config).await?;
    let action_queue = crate::services::operator_queue::ActionQueueSnapshot {
        action_items: action_queue
            .action_items
            .into_iter()
            .filter(|item| !is_commitment_action_item(item))
            .collect(),
        ..action_queue
    };
    let mesh_summary = if let Some(state) = state {
        Some(build_mesh_summary(state, action_queue.pending_writebacks.len() as u32).await?)
    } else {
        None
    };
    let planning_profile_summary =
        crate::services::planning_profile::load_planning_profile_proposal_summary(storage).await?;
    let commitment_scheduling_summary =
        crate::services::commitment_scheduling::load_commitment_scheduling_proposal_summary(
            storage,
        )
        .await?;
    let Some((computed_at, context)) = stored_context else {
        return Ok(empty_now(
            now_ts,
            &timezone.name,
            config,
            check_in,
            &action_queue,
            mesh_summary,
            planning_profile_summary,
            commitment_scheduling_summary,
            apple_behavior_summary.as_ref(),
        ));
    };

    let commitments = storage
        .list_commitments(Some(CommitmentStatus::Open), None, None, 200)
        .await?;
    let completed_commitments = storage
        .list_commitments(Some(CommitmentStatus::Done), None, None, 64)
        .await?;
    let cancelled_commitments = storage
        .list_commitments(Some(CommitmentStatus::Cancelled), None, None, 200)
        .await?;
    let completed_today = build_completed_today_tasks(
        storage,
        &timezone,
        &current_day,
        now,
        &commitments,
        &completed_commitments,
        &cancelled_commitments,
        &action_queue.pending_writebacks,
    )
    .await?;
    let sorted_commitments = sort_commitments(commitments, &timezone, now);
    let all_open_tasks = sorted_commitments.iter().map(now_task).collect::<Vec<_>>();
    let task_buckets = split_now_tasks(&context, sorted_commitments, &timezone, now, &current_day);

    let signal_ids = context.signals_used.clone();
    let calendar_selection = integrations::google_calendar_selection_filter(storage).await?;
    let calendar_overrides = load_calendar_override_settings(storage).await?;
    let mut events = storage
        .list_signals_by_ids(&signal_ids)
        .await?
        .into_iter()
        .filter(|signal| calendar_selection.includes_visible_signal(signal))
        .filter_map(|signal| calendar_event_from_signal(signal, &calendar_overrides))
        .filter(|event| event_overlaps_current_day(event, &current_day))
        .collect::<Vec<_>>();
    if events.is_empty() {
        events = storage
            .list_signals_in_window(
                Some("calendar_event"),
                current_day.start_ts - (24 * 60 * 60),
                current_day.end_ts,
                128,
            )
            .await?
            .into_iter()
            .filter(|signal| calendar_selection.includes_visible_signal(signal))
            .filter_map(|signal| calendar_event_from_signal(signal, &calendar_overrides))
            .filter(|event| event_overlaps_current_day(event, &current_day))
            .collect();
    }
    sort_now_events(&mut events);
    let next_event = events.iter().find(|event| event.start_ts > now_ts).cloned();
    let upcoming_events: Vec<NowEventOutput> = events
        .into_iter()
        .filter(|event| event.end_ts.unwrap_or(event.start_ts) >= now_ts)
        .take(5)
        .collect();
    let next_day = crate::services::timezone::current_day_window(
        &timezone,
        OffsetDateTime::from_unix_timestamp(current_day.end_ts)
            .unwrap_or(OffsetDateTime::UNIX_EPOCH),
    )?;
    let mut following_day_events = storage
        .list_signals_in_window(
            Some("calendar_event"),
            next_day.start_ts,
            next_day.end_ts,
            128,
        )
        .await?
        .into_iter()
        .filter(|signal| calendar_selection.includes_visible_signal(signal))
        .filter_map(|signal| calendar_event_from_signal(signal, &calendar_overrides))
        .filter(|event| event_overlaps_current_day(event, &next_day))
        .collect::<Vec<_>>();
    sort_now_events(&mut following_day_events);
    following_day_events.truncate(5);

    let integrations = integrations::get_integrations_with_config(storage, config).await?;
    let integrations = IntegrationSnapshotOutput {
        google_calendar: CalendarStatusOutput {
            connected: integrations.google_calendar.connected,
            all_calendars_selected: integrations.google_calendar.all_calendars_selected,
            any_selected: integrations
                .google_calendar
                .calendars
                .iter()
                .any(|calendar| calendar.sync_enabled),
            last_sync_at: integrations.google_calendar.last_sync_at,
            last_sync_status: integrations.google_calendar.last_sync_status.clone(),
            guidance: integrations
                .google_calendar
                .guidance
                .as_ref()
                .map(|guidance| IntegrationGuidanceOutput {
                    title: guidance.title.clone(),
                    detail: guidance.detail.clone(),
                }),
        },
        todoist: SyncStatusOutput {
            last_sync_at: integrations.todoist.last_sync_at,
            last_sync_status: integrations.todoist.last_sync_status.clone(),
            guidance: integrations.todoist.guidance.as_ref().map(|guidance| {
                IntegrationGuidanceOutput {
                    title: guidance.title.clone(),
                    detail: guidance.detail.clone(),
                }
            }),
        },
        activity: SyncStatusOutput {
            last_sync_at: integrations.activity.last_sync_at,
            last_sync_status: integrations.activity.last_sync_status.clone(),
            guidance: integrations.activity.guidance.as_ref().map(|guidance| {
                IntegrationGuidanceOutput {
                    title: guidance.title.clone(),
                    detail: guidance.detail.clone(),
                }
            }),
        },
        messaging: SyncStatusOutput {
            last_sync_at: integrations.messaging.last_sync_at,
            last_sync_status: integrations.messaging.last_sync_status.clone(),
            guidance: integrations.messaging.guidance.as_ref().map(|guidance| {
                IntegrationGuidanceOutput {
                    title: guidance.title.clone(),
                    detail: guidance.detail.clone(),
                }
            }),
        },
    };
    let freshness = build_freshness(wall_now_ts, computed_at, &integrations, &calendar_selection);
    let trust_readiness = build_trust_readiness(storage, &freshness, &action_queue).await?;
    let people = storage.list_people().await?;
    let schedule_empty_message = schedule_empty_message(&integrations, upcoming_events.is_empty());
    let attention_reasons =
        merge_attention_reasons(&context.attention_reasons, &recent_watch_signals);
    let reasons = build_reasons_typed(&context, &attention_reasons);
    let day_plan =
        crate::services::day_plan::derive_current_day_plan(storage, &context, now_ts).await?;
    let reflow_status = crate::services::reflow::current_status_for_snapshot(&context).cloned();
    let reflow = crate::services::reflow::derive_current_reflow(storage, &context, now_ts).await?;
    let overview = build_overview(
        &context,
        now_ts,
        &schedule_empty_message,
        next_event.as_ref(),
        &task_buckets,
        check_in.as_ref(),
        reflow.as_ref(),
        &action_queue.action_items,
        &freshness,
        &trust_readiness,
    );
    let header = Some(build_header(
        config,
        &action_queue.action_items,
        check_in.as_ref(),
        reflow.as_ref(),
        reflow_status.as_ref(),
        &planning_profile_summary,
        &commitment_scheduling_summary,
    ));
    let status_row = Some(build_status_row(
        now,
        &timezone,
        &task_buckets,
        next_event.as_ref(),
    ));
    let context_line = Some(build_context_line(
        &overview,
        &task_buckets,
        next_event.as_ref(),
        &trust_readiness,
    ));
    let task_lane = Some(build_task_lane(
        &context,
        &task_buckets,
        &all_open_tasks,
        &timezone,
        now,
        &current_day,
        completed_today,
    ));
    let next_up_items =
        build_next_up_items(&upcoming_events, task_lane.as_ref(), &timezone, now_ts);
    let progress = build_progress(task_lane.as_ref());
    let docked_input = Some(build_docked_input());
    let nudge_bars = build_nudge_bars(
        check_in.as_ref(),
        reflow.as_ref(),
        &action_queue.action_items,
        mesh_summary.as_ref(),
    );

    Ok(NowOutput {
        computed_at,
        timezone: timezone.name,
        header,
        mesh_summary,
        status_row,
        context_line,
        nudge_bars,
        task_lane,
        next_up_items,
        progress,
        docked_input,
        overview,
        summary: NowSummaryOutput {
            mode: label_for_mode(context.mode.as_str()),
            phase: label_for_phase(context.morning_state.as_str()),
            meds: label_for_meds(context.meds_status.as_str()),
            risk: risk_summary(
                context.global_risk_level.as_str(),
                context.global_risk_score,
            ),
        },
        schedule: NowScheduleOutput {
            empty_message: schedule_empty_message,
            next_event,
            upcoming_events,
            following_day_events,
        },
        tasks: NowTasksOutput {
            todoist: all_open_tasks
                .iter()
                .filter(|task| task.source_type.eq_ignore_ascii_case("todoist"))
                .cloned()
                .collect(),
            other_open: all_open_tasks
                .iter()
                .filter(|task| !task.source_type.eq_ignore_ascii_case("todoist"))
                .cloned()
                .collect(),
            next_commitment: task_buckets.next_commitment,
        },
        attention: NowAttentionOutput {
            state: label_for_attention(context.attention_state.as_str()),
            drift: label_for_drift(context.drift_type.as_deref().unwrap_or("none")),
            severity: label_for_severity(context.drift_severity.as_deref().unwrap_or("none")),
            confidence: context.attention_confidence,
            reasons: attention_reasons,
        },
        sources: NowSourcesOutput {
            git_activity: context_source_activity_typed(
                &context,
                "git_activity_summary",
                "Git activity",
                context.git_activity_summary.clone(),
            ),
            health: apple_behavior_summary
                .as_ref()
                .map(|summary| NowSourceActivityOutput {
                    label: "Apple behavior".to_string(),
                    timestamp: summary.generated_at,
                    summary: crate::services::apple_behavior::summary_to_source_activity(summary),
                })
                .or_else(|| {
                    context_source_activity_typed(
                        &context,
                        "health_summary",
                        "Health",
                        context.health_summary.clone(),
                    )
                }),
            mood: context_source_activity_typed(
                &context,
                "mood_summary",
                "Mood",
                context.mood_summary.clone(),
            ),
            pain: context_source_activity_typed(
                &context,
                "pain_summary",
                "Pain",
                context.pain_summary.clone(),
            ),
            note_document: context_source_activity_typed(
                &context,
                "note_document_summary",
                "Recent note",
                context.note_document_summary.clone(),
            ),
            assistant_message: context_source_activity_typed(
                &context,
                "assistant_message_summary",
                "Recent transcript",
                context.assistant_message_summary.clone(),
            ),
        },
        freshness,
        trust_readiness,
        planning_profile_summary: (!planning_profile_summary.is_empty())
            .then_some(planning_profile_summary),
        commitment_scheduling_summary: (!commitment_scheduling_summary.is_empty())
            .then_some(commitment_scheduling_summary),
        check_in,
        day_plan,
        reflow,
        reflow_status,
        action_items: select_now_action_items(&action_queue.action_items, 5),
        review_snapshot: action_queue.review_snapshot,
        pending_writebacks: action_queue.pending_writebacks,
        conflicts: action_queue.conflicts,
        people,
        reasons,
        debug: NowDebugOutput {
            raw_context: context.clone().into_json(),
            signals_used: context.signals_used.clone(),
            commitments_used: context.commitments_used.clone(),
            risk_used: context.risk_used.clone(),
        },
    })
}
