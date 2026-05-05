use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use std::collections::{HashMap, HashSet};
use time::OffsetDateTime;
use tracing::warn;
use vel_config::{AppConfig, NowCountDisplayMode, NowTitleMode};
use vel_core::{
    normalize_risk_level, ActionItem, ActionKind, CheckInCard, Commitment, CommitmentStatus,
    CurrentContextReflowStatus, CurrentContextV1, ReflowCard, ReflowSeverity, ReviewSnapshot,
    WritebackOperationKind, WritebackOperationRecord, WritebackStatus,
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

#[derive(Debug, Clone)]
pub struct UpdateTaskLaneCommand {
    pub commitment_id: String,
    pub lane: String,
    pub position: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct UpdateTaskDueCommand {
    pub commitment_id: String,
    pub due_at: JsonValue,
}

pub async fn update_task_lane(
    state: &AppState,
    command: UpdateTaskLaneCommand,
) -> Result<NowOutput, AppError> {
    let commitment_id = command.commitment_id.trim();
    if commitment_id.is_empty() {
        return Err(AppError::bad_request("commitment_id must not be empty"));
    }
    let lane = match command.lane.trim() {
        "active" | "next_up" | "if_time_allows" | "completed" => command.lane.trim(),
        _ => return Err(AppError::bad_request("invalid lane")),
    };

    let (_, mut context) = state
        .storage
        .get_current_context()
        .await?
        .unwrap_or((0, CurrentContextV1::default()));
    let commitment = state
        .storage
        .get_commitment_by_id(commitment_id)
        .await?
        .ok_or_else(|| AppError::not_found("commitment not found"))?;

    remove_commitment_from_all_lanes(&mut context, commitment_id);

    let mut status_update = None;
    let mut due_update = None;
    let mut metadata_update = None;
    let mut lane_writeback = None;
    let mut schedule_writeback = None;

    if lane == "completed" && commitment.status != CommitmentStatus::Done {
        status_update = Some(CommitmentStatus::Done);
        if commitment.source_type == "todoist" {
            lane_writeback = Some(TodoistLaneWriteback::Complete);
        }
    } else if lane != "completed" && commitment.status == CommitmentStatus::Done {
        status_update = Some(CommitmentStatus::Open);
        if commitment.source_type == "todoist" {
            lane_writeback = Some(TodoistLaneWriteback::Reopen);
        }
    }

    if lane == "next_up" {
        let assignment = current_day_assignment(state, &commitment).await?;
        due_update = Some(Some(assignment.due_at));
        metadata_update = Some(assignment.metadata);
        if commitment.source_type == "todoist" {
            schedule_writeback = Some(assignment.session_date);
        }
    }

    let target = match lane {
        "active" => &mut context.task_lanes.active_commitment_ids,
        "next_up" => &mut context.task_lanes.next_up_commitment_ids,
        "if_time_allows" => &mut context.task_lanes.if_time_allows_commitment_ids,
        _ => &mut context.task_lanes.completed_commitment_ids,
    };
    let position = command.position.unwrap_or(target.len()).min(target.len());
    target.insert(position, commitment_id.to_string());
    context.next_commitment_id = context
        .task_lanes
        .active_commitment_ids
        .first()
        .cloned()
        .or_else(|| context.task_lanes.next_up_commitment_ids.first().cloned());

    persist_now_task_mutation(
        state,
        commitment_id,
        status_update,
        due_update,
        metadata_update.as_ref(),
        &context,
    )
    .await?;

    if let Some(action) = lane_writeback {
        try_todoist_lane_writeback(state, commitment_id, action).await;
    }
    if let Some(session_date) = schedule_writeback {
        try_todoist_schedule_writeback(state, commitment_id, session_date).await;
    }

    get_now_internal(&state.storage, &state.config, Some(state)).await
}

pub async fn update_task_due(
    state: &AppState,
    command: UpdateTaskDueCommand,
) -> Result<NowOutput, AppError> {
    let commitment_id = command.commitment_id.trim();
    if commitment_id.is_empty() {
        return Err(AppError::bad_request("commitment_id must not be empty"));
    }
    let due_at = parse_task_due_at(command.due_at)?;

    let (_, mut context) = state
        .storage
        .get_current_context()
        .await?
        .unwrap_or((0, CurrentContextV1::default()));
    let commitment = state
        .storage
        .get_commitment_by_id(commitment_id)
        .await?
        .ok_or_else(|| AppError::not_found("commitment not found"))?;

    let mut metadata = commitment.metadata_json.clone();
    match due_at {
        Some(value) => {
            let timezone = crate::services::timezone::resolve_timezone(&state.storage).await?;
            let scheduled_for =
                crate::services::timezone::current_day_date_string(&timezone, value)?;
            metadata["scheduled_for"] = json!(scheduled_for);
            metadata["has_due_time"] = json!(false);
            metadata["assigned_via_now_lane"] = json!("manual_due_update");
        }
        None => {
            metadata["scheduled_for"] = JsonValue::Null;
            metadata["has_due_time"] = json!(false);
            metadata["assigned_via_now_lane"] = JsonValue::Null;
        }
    }

    remove_commitment_from_all_lanes(&mut context, commitment_id);
    context.next_commitment_id = context
        .task_lanes
        .active_commitment_ids
        .first()
        .cloned()
        .or_else(|| context.task_lanes.next_up_commitment_ids.first().cloned());
    if context.next_commitment_id.as_deref() == Some(commitment_id) {
        context.next_commitment_id = None;
    }

    persist_now_task_mutation(
        state,
        commitment_id,
        None,
        Some(due_at),
        Some(&metadata),
        &context,
    )
    .await?;

    get_now_internal(&state.storage, &state.config, Some(state)).await
}

pub async fn reschedule_tasks_to_today(
    state: &AppState,
    commitment_ids: Vec<String>,
) -> Result<NowOutput, AppError> {
    let commitment_ids = commitment_ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();

    if commitment_ids.is_empty() {
        return Err(AppError::bad_request("commitment_ids must not be empty"));
    }

    for commitment_id in commitment_ids {
        let commitment = state
            .storage
            .get_commitment_by_id(&commitment_id)
            .await?
            .ok_or_else(|| AppError::not_found("commitment not found"))?;
        assign_commitment_to_current_day(state, &commitment).await?;
    }

    get_now_internal(&state.storage, &state.config, Some(state)).await
}

fn parse_task_due_at(value: JsonValue) -> Result<Option<OffsetDateTime>, AppError> {
    match value {
        JsonValue::Null => Ok(None),
        JsonValue::String(raw) => {
            OffsetDateTime::parse(raw.trim(), &time::format_description::well_known::Rfc3339)
                .map(Some)
                .map_err(|_| AppError::bad_request("due_at must be RFC3339 or null"))
        }
        _ => Err(AppError::bad_request("due_at must be RFC3339 or null")),
    }
}

async fn persist_now_task_mutation(
    state: &AppState,
    commitment_id: &str,
    status: Option<CommitmentStatus>,
    due_at: Option<Option<OffsetDateTime>>,
    metadata_json: Option<&JsonValue>,
    context: &CurrentContextV1,
) -> Result<(), AppError> {
    let context_json = serde_json::to_string(context)
        .map_err(|error| AppError::internal(format!("serialize current context: {error}")))?;
    let computed_at = OffsetDateTime::now_utc().unix_timestamp();
    if status.is_some() || due_at.is_some() || metadata_json.is_some() {
        state
            .storage
            .update_commitment_and_current_context(
                commitment_id,
                None,
                status,
                due_at,
                None,
                None,
                metadata_json,
                computed_at,
                &context_json,
            )
            .await?;
    } else {
        state
            .storage
            .set_current_context(computed_at, &context_json)
            .await?;
    }
    Ok(())
}

fn remove_commitment_from_all_lanes(context: &mut CurrentContextV1, commitment_id: &str) {
    context
        .task_lanes
        .active_commitment_ids
        .retain(|id| id != commitment_id);
    context
        .task_lanes
        .next_up_commitment_ids
        .retain(|id| id != commitment_id);
    context
        .task_lanes
        .if_time_allows_commitment_ids
        .retain(|id| id != commitment_id);
    context
        .task_lanes
        .completed_commitment_ids
        .retain(|id| id != commitment_id);
}

enum TodoistLaneWriteback {
    Complete,
    Reopen,
}

async fn try_todoist_lane_writeback(
    state: &AppState,
    commitment_id: &str,
    action: TodoistLaneWriteback,
) {
    let result = match action {
        TodoistLaneWriteback::Complete => {
            crate::services::writeback::todoist_complete_task(
                &state.storage,
                &state.config,
                "vel-local",
                commitment_id,
            )
            .await
        }
        TodoistLaneWriteback::Reopen => {
            crate::services::writeback::todoist_reopen_task(
                &state.storage,
                &state.config,
                "vel-local",
                commitment_id,
            )
            .await
        }
    };

    if let Err(error) = result {
        warn!(
            commitment_id,
            error = %error,
            "todoist now task lane writeback failed; local lane state was preserved"
        );
    }
}

struct CurrentDayAssignment {
    due_at: OffsetDateTime,
    session_date: String,
    metadata: JsonValue,
}

async fn current_day_assignment(
    state: &AppState,
    commitment: &Commitment,
) -> Result<CurrentDayAssignment, AppError> {
    let timezone = crate::services::timezone::resolve_timezone(&state.storage).await?;
    let current_day =
        crate::services::timezone::current_day_window(&timezone, OffsetDateTime::now_utc())?;
    let session_date = current_day.session_date.clone();
    let due_at = OffsetDateTime::from_unix_timestamp(current_day.end_ts - 1)
        .map_err(|error| AppError::internal(format!("compute current-day due_at: {error}")))?;
    let mut metadata = commitment.metadata_json.clone();
    metadata["assigned_via_now_lane"] = json!("next_up");
    metadata["scheduled_for"] = json!(session_date.as_str());
    metadata["has_due_time"] = json!(false);
    Ok(CurrentDayAssignment {
        due_at,
        session_date,
        metadata,
    })
}

async fn assign_commitment_to_current_day(
    state: &AppState,
    commitment: &Commitment,
) -> Result<(), AppError> {
    let assignment = current_day_assignment(state, commitment).await?;
    state
        .storage
        .update_commitment(
            commitment.id.as_ref(),
            None,
            None,
            Some(Some(assignment.due_at)),
            None,
            None,
            Some(&assignment.metadata),
        )
        .await?;
    if commitment.source_type == "todoist" {
        try_todoist_schedule_writeback(state, commitment.id.as_ref(), assignment.session_date)
            .await;
    }
    Ok(())
}

async fn try_todoist_schedule_writeback(
    state: &AppState,
    commitment_id: &str,
    session_date: String,
) {
    if let Err(error) = crate::services::writeback::todoist_update_task(
        &state.storage,
        &state.config,
        "vel-local",
        commitment_id,
        crate::services::integrations_todoist::TodoistTaskMutation {
            content: None,
            project_id: None,
            scheduled_for: Some(session_date),
            priority: None,
            waiting_on: None,
            review_state: None,
            tags: None,
        },
    )
    .await
    {
        warn!(
            error = %error,
            commitment_id,
            "failed to write back rescheduled Todoist commitment"
        );
    }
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
        .and_then(|(computed_at, _)| {
            (*computed_at > 0)
                .then_some(*computed_at)
                .and_then(|value| OffsetDateTime::from_unix_timestamp(value).ok())
        })
        .unwrap_or(wall_now);
    let now_ts = now.unix_timestamp();
    let current_day = crate::services::timezone::current_day_window(&timezone, now)?;
    let sleep_boundary = crate::services::sleep_boundary::current_sleep_boundary(
        storage,
        &timezone,
        now,
        &current_day,
    )
    .await?;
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
    let (computed_at, context) = match stored_context {
        Some((computed_at, mut context)) if computed_at > 0 => {
            context.computed_at = computed_at;
            (computed_at, context)
        }
        Some((_, mut context)) => {
            context.computed_at = now_ts;
            (now_ts, context)
        }
        None => (
            now_ts,
            CurrentContextV1 {
                computed_at: now_ts,
                ..CurrentContextV1::default()
            },
        ),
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
    let upcoming_events: Vec<NowEventOutput> = events.into_iter().take(8).collect();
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
        sleep_boundary,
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
