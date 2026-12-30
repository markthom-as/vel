use super::*;
use super::{builders::*, calendar::*, labels::*, tasks::*, trust::*};
use serde_json::{json, Value as JsonValue};
use time::OffsetDateTime;
use time::{Duration, Month};
use vel_core::{
    ActionEvidenceRef, ActionItem, ActionKind, ActionPermissionMode, ActionScopeAffinity,
    ActionState, ActionSurface, Commitment, CommitmentId, CommitmentStatus, ContextMigrator,
    CurrentContextV1, IntegrationFamily, ReviewSnapshot, WritebackOperationId,
    WritebackOperationKind, WritebackOperationRecord, WritebackRisk, WritebackStatus,
    WritebackTargetRef,
};
use vel_storage::{CommitmentInsert, Storage};

#[test]
fn pending_medication_today_outranks_ordinary_task() {
    let now = fixed_now();
    let med = commitment_fixture(
        "Take meds",
        Some(now.replace_hour(9).unwrap()),
        Some("medication"),
        json!({ "has_due_time": true }),
    );
    let ordinary = commitment_fixture("Reply to email", None, Some("todo"), json!({}));

    assert_eq!(
        compare_commitments(&med, &ordinary, now),
        std::cmp::Ordering::Less
    );
}

#[test]
fn overdue_task_outranks_no_due_task() {
    let now = fixed_now();
    let overdue = commitment_fixture(
        "Ship report",
        Some(now - Duration::hours(2)),
        Some("todo"),
        json!({ "has_due_time": true }),
    );
    let no_due = commitment_fixture("Clean inbox", None, Some("todo"), json!({}));

    assert_eq!(
        compare_commitments(&overdue, &no_due, now),
        std::cmp::Ordering::Less
    );
}

#[test]
fn due_today_with_time_outranks_no_due_task() {
    let now = fixed_now();
    let due_soon = commitment_fixture(
        "Prepare notes",
        Some(now + Duration::hours(3)),
        Some("todo"),
        json!({ "has_due_time": true }),
    );
    let no_due = commitment_fixture("Someday idea", None, Some("todo"), json!({}));

    assert_eq!(
        compare_commitments(&due_soon, &no_due, now),
        std::cmp::Ordering::Less
    );
}

#[test]
fn todoist_all_day_due_today_is_not_overdue_after_midnight_utc() {
    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = OffsetDateTime::parse(
        "2026-04-30T23:30:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let due_at = OffsetDateTime::parse(
        "2026-04-30T00:00:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap();

    let (label, is_overdue) = due_label_for_lane_item(
        Some(due_at),
        Some("2026-04-30"),
        "next_up",
        &timezone,
        now,
        &current_day,
    );

    assert_eq!(label.as_deref(), Some("Today"));
    assert!(!is_overdue);
}

#[test]
fn todoist_all_day_due_before_current_day_is_overdue() {
    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = OffsetDateTime::parse(
        "2026-04-30T15:00:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let due_at = OffsetDateTime::parse(
        "2026-04-29T00:00:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap();

    let (label, is_overdue) = due_label_for_lane_item(
        Some(due_at),
        Some("2026-04-29"),
        "next_up",
        &timezone,
        now,
        &current_day,
    );

    assert_eq!(label.as_deref(), Some("Overdue"));
    assert!(is_overdue);
}

#[test]
fn calendar_event_from_signal_applies_persisted_override() {
    let signal = vel_storage::SignalRecord {
        signal_id: "sig_calendar_1".to_string(),
        signal_type: "calendar_event".to_string(),
        source: "google_calendar".to_string(),
        source_ref: Some("google_calendar:cal_1:evt_1".to_string()),
        timestamp: 1_710_003_600,
        payload_json: json!({
            "event_id": "evt_1",
            "calendar_id": "cal_1",
            "calendar_name": "Primary",
            "title": "Design review",
            "start": 1_710_003_600,
            "end": 1_710_007_200,
            "location": "Studio",
            "prep_minutes": 15,
            "travel_minutes": 0
        }),
        created_at: 1_710_000_000,
    };
    let overrides = CalendarOverrideSettings {
        overrides: vec![CalendarOverrideRecord {
            event_id: "evt_1".to_string(),
            calendar_id: Some("cal_1".to_string()),
            start_ts: 1_710_005_400,
            end_ts: Some(1_710_009_000),
            updated_at: 1_710_000_100,
        }],
    };

    let event = calendar_event_from_signal(signal, &overrides).expect("calendar event");

    assert_eq!(event.event_id.as_deref(), Some("evt_1"));
    assert_eq!(event.calendar_name.as_deref(), Some("Primary"));
    assert_eq!(event.start_ts, 1_710_005_400);
    assert_eq!(event.end_ts, Some(1_710_009_000));
    assert!(event.rescheduled);
}

#[tokio::test]
async fn get_now_fallback_keeps_today_events_when_future_events_exceed_limit() {
    let storage = Storage::connect(":memory:").await.unwrap();
    storage.migrate().await.unwrap();
    storage
        .set_setting("timezone", &serde_json::json!("America/Denver"))
        .await
        .unwrap();
    storage
        .set_setting(
            "integration_google_calendar",
            &json!({
                "all_calendars_selected": false,
                "calendars": [
                    {
                        "id": "routine",
                        "summary": "Routine",
                        "primary": false,
                        "sync_enabled": true,
                        "display_enabled": true
                    }
                ]
            }),
        )
        .await
        .unwrap();

    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = time::macros::datetime!(2026-03-24 18:30:00 UTC);
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    storage
        .set_current_context(
            now.unix_timestamp(),
            &serde_json::to_string(&CurrentContextV1 {
                computed_at: now.unix_timestamp(),
                ..CurrentContextV1::default()
            })
            .unwrap(),
        )
        .await
        .unwrap();

    storage
        .insert_signal(vel_storage::SignalInsert {
            signal_type: "calendar_event".to_string(),
            source: "google_calendar".to_string(),
            source_ref: Some("today-event".to_string()),
            timestamp: current_day.start_ts + (18 * 60 * 60),
            payload_json: Some(json!({
                "event_id": "evt_today",
                "calendar_id": "routine",
                "calendar_name": "Routine",
                "title": "block:workout",
                "start": current_day.start_ts + (18 * 60 * 60),
                "end": current_day.start_ts + (21 * 60 * 60),
                "status": "confirmed"
            })),
        })
        .await
        .unwrap();

    for index in 0..200 {
        let start_ts = current_day.end_ts + ((index as i64 + 1) * 3600);
        storage
            .insert_signal(vel_storage::SignalInsert {
                signal_type: "calendar_event".to_string(),
                source: "google_calendar".to_string(),
                source_ref: Some(format!("future-now-event-{index}")),
                timestamp: start_ts,
                payload_json: Some(json!({
                    "event_id": format!("evt_future_{index}"),
                    "calendar_id": "routine",
                    "calendar_name": "Routine",
                    "title": format!("Future {index}"),
                    "start": start_ts,
                    "end": start_ts + 1800,
                    "status": "confirmed"
                })),
            })
            .await
            .unwrap();
    }

    let now_output = get_now(&storage, &vel_config::AppConfig::default())
        .await
        .unwrap();

    assert_eq!(now_output.schedule.upcoming_events.len(), 1);
    assert_eq!(
        now_output.schedule.upcoming_events[0].title,
        "block:workout"
    );
}

#[tokio::test]
async fn get_now_without_current_context_projects_local_commitments() {
    let storage = Storage::connect(":memory:").await.unwrap();
    storage.migrate().await.unwrap();
    let due_at = OffsetDateTime::now_utc() + Duration::hours(1);
    storage
        .insert_commitment(CommitmentInsert {
            text: "Run local-only task".to_string(),
            source_type: "local".to_string(),
            source_id: String::new(),
            status: CommitmentStatus::Open,
            due_at: Some(due_at),
            project: Some("Vel".to_string()),
            commitment_kind: Some("todo".to_string()),
            metadata_json: Some(json!({ "has_due_time": true })),
        })
        .await
        .unwrap();
    let context_before = storage
        .get_current_context()
        .await
        .unwrap()
        .map(|(computed_at, context)| (computed_at, context.into_json()));

    let now_output = get_now(&storage, &vel_config::AppConfig::default())
        .await
        .unwrap();
    let context_after = storage
        .get_current_context()
        .await
        .unwrap()
        .map(|(computed_at, context)| (computed_at, context.into_json()));

    assert_eq!(
        context_after, context_before,
        "fallback projection must not persist or mutate current context"
    );
    let task_lane = now_output.task_lane.expect("task lane should be present");
    assert_eq!(
        task_lane
            .next_up
            .iter()
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Run local-only task"]
    );
    assert_eq!(now_output.tasks.todoist.len(), 0);
    assert_eq!(
        now_output
            .tasks
            .other_open
            .iter()
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Run local-only task"]
    );
}

#[tokio::test]
async fn get_now_keeps_completed_current_day_calendar_events() {
    let storage = Storage::connect(":memory:").await.unwrap();
    storage.migrate().await.unwrap();
    storage
        .set_setting("timezone", &serde_json::json!("America/Denver"))
        .await
        .unwrap();
    storage
        .set_setting(
            "integration_google_calendar",
            &json!({
                "all_calendars_selected": true,
                "calendars": []
            }),
        )
        .await
        .unwrap();

    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = time::macros::datetime!(2026-03-24 18:30:00 UTC);
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    storage
        .set_current_context(
            now.unix_timestamp(),
            &serde_json::to_string(&CurrentContextV1 {
                computed_at: now.unix_timestamp(),
                ..CurrentContextV1::default()
            })
            .unwrap(),
        )
        .await
        .unwrap();

    let past_start = current_day.start_ts + (9 * 60 * 60);
    let future_start = current_day.start_ts + (20 * 60 * 60);
    for (source_ref, title, start, end) in [
        ("past-event", "Already met", past_start, past_start + 1800),
        (
            "future-event",
            "Next meeting",
            future_start,
            future_start + 1800,
        ),
    ] {
        storage
            .insert_signal(vel_storage::SignalInsert {
                signal_type: "calendar_event".to_string(),
                source: "google_calendar".to_string(),
                source_ref: Some(source_ref.to_string()),
                timestamp: start,
                payload_json: Some(json!({
                    "event_id": source_ref,
                    "calendar_id": "primary",
                    "calendar_name": "Primary",
                    "title": title,
                    "start": start,
                    "end": end,
                    "status": "confirmed"
                })),
            })
            .await
            .unwrap();
    }

    let now_output = get_now(&storage, &vel_config::AppConfig::default())
        .await
        .unwrap();
    let titles = now_output
        .schedule
        .upcoming_events
        .iter()
        .map(|event| event.title.as_str())
        .collect::<Vec<_>>();

    assert!(titles.contains(&"Already met"));
    assert!(titles.contains(&"Next meeting"));
}

#[tokio::test]
async fn get_now_filters_out_hidden_display_google_calendar_events() {
    let storage = Storage::connect(":memory:").await.unwrap();
    storage.migrate().await.unwrap();
    storage
        .set_setting("timezone", &serde_json::json!("America/Denver"))
        .await
        .unwrap();
    storage
        .set_setting(
            "integration_google_calendar",
            &json!({
                "all_calendars_selected": true,
                "calendars": [
                    {
                        "id": "cal_visible",
                        "summary": "Visible",
                        "primary": false,
                        "sync_enabled": true,
                        "display_enabled": true
                    },
                    {
                        "id": "cal_hidden",
                        "summary": "Hidden",
                        "primary": false,
                        "sync_enabled": true,
                        "display_enabled": false
                    }
                ]
            }),
        )
        .await
        .unwrap();

    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = time::macros::datetime!(2026-03-24 14:30:00 UTC);
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    storage
        .set_current_context(
            now.unix_timestamp(),
            &serde_json::to_string(&CurrentContextV1 {
                computed_at: now.unix_timestamp(),
                ..CurrentContextV1::default()
            })
            .unwrap(),
        )
        .await
        .unwrap();

    storage
        .insert_signal(vel_storage::SignalInsert {
            signal_type: "calendar_event".to_string(),
            source: "google_calendar".to_string(),
            source_ref: Some("visible-event".to_string()),
            timestamp: current_day.start_ts + (10 * 60 * 60),
            payload_json: Some(json!({
                "event_id": "evt_visible",
                "calendar_id": "cal_visible",
                "calendar_name": "Visible",
                "title": "Visible event",
                "start": current_day.start_ts + (10 * 60 * 60),
                "end": current_day.start_ts + (10 * 60 * 60 + 15 * 60),
                "status": "confirmed"
            })),
        })
        .await
        .unwrap();
    storage
        .insert_signal(vel_storage::SignalInsert {
            signal_type: "calendar_event".to_string(),
            source: "google_calendar".to_string(),
            source_ref: Some("hidden-event".to_string()),
            timestamp: current_day.start_ts + (11 * 60 * 60),
            payload_json: Some(json!({
                "event_id": "evt_hidden",
                "calendar_id": "cal_hidden",
                "calendar_name": "Hidden",
                "title": "Hidden event",
                "start": current_day.start_ts + (11 * 60 * 60),
                "end": current_day.start_ts + (11 * 60 * 60 + 15 * 60),
                "status": "confirmed"
            })),
        })
        .await
        .unwrap();

    let now_output = get_now(&storage, &vel_config::AppConfig::default())
        .await
        .unwrap();

    assert_eq!(now_output.schedule.upcoming_events.len(), 1);
    assert_eq!(
        now_output.schedule.upcoming_events[0].title,
        "Visible event"
    );
    assert!(!now_output
        .next_up_items
        .iter()
        .any(|item| item.title == "Hidden event"));
}

#[tokio::test]
async fn get_now_filters_out_hidden_display_google_calendar_events_from_following_day_events() {
    let storage = Storage::connect(":memory:").await.unwrap();
    storage.migrate().await.unwrap();
    storage
        .set_setting("timezone", &serde_json::json!("America/Denver"))
        .await
        .unwrap();
    storage
        .set_setting(
            "integration_google_calendar",
            &json!({
                "all_calendars_selected": true,
                "calendars": [
                    {
                        "id": "cal_visible",
                        "summary": "Visible",
                        "primary": false,
                        "sync_enabled": true,
                        "display_enabled": true
                    },
                    {
                        "id": "cal_hidden",
                        "summary": "Hidden",
                        "primary": false,
                        "sync_enabled": true,
                        "display_enabled": false
                    }
                ]
            }),
        )
        .await
        .unwrap();

    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = time::macros::datetime!(2026-03-24 14:30:00 UTC);
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let next_day = crate::services::timezone::current_day_window(
        &timezone,
        OffsetDateTime::from_unix_timestamp(current_day.end_ts + 1).unwrap(),
    )
    .unwrap();
    storage
        .set_current_context(
            now.unix_timestamp(),
            &serde_json::to_string(&CurrentContextV1 {
                computed_at: now.unix_timestamp(),
                ..CurrentContextV1::default()
            })
            .unwrap(),
        )
        .await
        .unwrap();

    storage
        .insert_signal(vel_storage::SignalInsert {
            signal_type: "calendar_event".to_string(),
            source: "google_calendar".to_string(),
            source_ref: Some("visible-following-event".to_string()),
            timestamp: next_day.start_ts + (10 * 60 * 60),
            payload_json: Some(json!({
                "event_id": "evt_visible_next",
                "calendar_id": "cal_visible",
                "calendar_name": "Visible",
                "title": "Visible tomorrow event",
                "start": next_day.start_ts + (10 * 60 * 60),
                "end": next_day.start_ts + (10 * 60 * 60 + 15 * 60),
                "status": "confirmed"
            })),
        })
        .await
        .unwrap();
    storage
        .insert_signal(vel_storage::SignalInsert {
            signal_type: "calendar_event".to_string(),
            source: "google_calendar".to_string(),
            source_ref: Some("hidden-following-event".to_string()),
            timestamp: next_day.start_ts + (11 * 60 * 60),
            payload_json: Some(json!({
                "event_id": "evt_hidden_next",
                "calendar_id": "cal_hidden",
                "calendar_name": "Hidden",
                "title": "Hidden tomorrow event",
                "start": next_day.start_ts + (11 * 60 * 60),
                "end": next_day.start_ts + (11 * 60 * 60 + 15 * 60),
                "status": "confirmed"
            })),
        })
        .await
        .unwrap();

    let now_output = get_now(&storage, &vel_config::AppConfig::default())
        .await
        .unwrap();

    assert_eq!(now_output.schedule.following_day_events.len(), 1);
    assert_eq!(
        now_output.schedule.following_day_events[0].title,
        "Visible tomorrow event"
    );
    assert!(!now_output
        .schedule
        .following_day_events
        .iter()
        .any(|event| event.title == "Hidden tomorrow event"));
}

#[test]
fn high_priority_beats_plain_backlog_task() {
    let now = fixed_now();
    let high_priority = commitment_fixture(
        "Urgent follow-up",
        None,
        Some("todo"),
        json!({ "priority": 4 }),
    );
    let backlog = commitment_fixture(
        "Backlog cleanup",
        None,
        Some("todo"),
        json!({ "priority": 1 }),
    );

    assert_eq!(
        compare_commitments(&high_priority, &backlog, now),
        std::cmp::Ordering::Less
    );
}

#[test]
fn now_task_renders_todoist_priority_as_p_tag_before_labels() {
    let task = now_task(&commitment_fixture(
        "Urgent follow-up",
        None,
        Some("todo"),
        json!({
            "priority": 4,
            "labels": ["deep_work", "P4"]
        }),
    ));

    assert_eq!(task.tags, vec!["P1", "deep_work"]);
}

#[test]
fn late_night_current_day_bucket_keeps_commitments_in_play() {
    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = time::Date::from_calendar_date(2026, Month::March, 17)
        .unwrap()
        .with_hms(7, 30, 0)
        .unwrap()
        .assume_utc();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let context = CurrentContextV1::default();
    let same_session_commitment = commitment_fixture(
        "Finish standup notes",
        Some(
            time::Date::from_calendar_date(2026, Month::March, 17)
                .unwrap()
                .with_hms(8, 30, 0)
                .unwrap()
                .assume_utc(),
        ),
        Some("todo"),
        json!({ "has_due_time": true }),
    );
    let backlog_task = commitment_fixture("Backlog cleanup", None, Some("todo"), json!({}));

    let buckets = split_now_tasks(
        &context,
        vec![backlog_task, same_session_commitment],
        &timezone,
        now,
        &current_day,
    );

    assert_eq!(current_day.session_date, "2026-03-16");
    assert_eq!(
        buckets
            .next_commitment
            .as_ref()
            .map(|task| task.text.as_str()),
        Some("Finish standup notes")
    );
    assert_eq!(buckets.in_play.len(), 0);
    assert_eq!(buckets.pullable.len(), 1);
    assert_eq!(buckets.pullable[0].text, "Backlog cleanup");
}

#[test]
fn split_now_tasks_preserves_full_in_play_and_pullable_sets() {
    let timezone = crate::services::timezone::ResolvedTimeZone::utc();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let context = CurrentContextV1::default();
    let mut commitments = Vec::new();

    for index in 0..8 {
        commitments.push(commitment_fixture(
            &format!("Overdue {}", index + 1),
            Some(now - Duration::hours((index + 1) as i64)),
            Some("todo"),
            json!({ "has_due_time": true }),
        ));
    }

    for index in 0..7 {
        commitments.push(commitment_fixture(
            &format!("Backlog {}", index + 1),
            None,
            Some("todo"),
            json!({}),
        ));
    }

    let buckets = split_now_tasks(&context, commitments, &timezone, now, &current_day);

    assert_eq!(
        buckets
            .next_commitment
            .as_ref()
            .map(|task| task.text.as_str()),
        Some("Overdue 1")
    );
    assert_eq!(buckets.in_play.len(), 7);
    assert_eq!(buckets.pullable.len(), 7);
    assert_eq!(buckets.in_play[0].text, "Overdue 2");
    assert_eq!(buckets.pullable[0].text, "Backlog 1");
}

#[test]
fn default_task_lane_keeps_uncommitted_items_in_next_up() {
    let timezone = crate::services::timezone::ResolvedTimeZone::utc();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let context = CurrentContextV1::default();
    let commitments = sort_commitments(
        vec![
            commitment_fixture("Backlog cleanup", None, Some("todo"), json!({})),
            commitment_fixture(
                "Today task",
                Some(now + Duration::hours(2)),
                Some("todo"),
                json!({ "has_due_time": true }),
            ),
            commitment_fixture(
                "Overdue task",
                Some(now - Duration::hours(1)),
                Some("todo"),
                json!({ "has_due_time": true }),
            ),
        ],
        &timezone,
        now,
    );
    let all_open_tasks = commitments.iter().map(now_task).collect::<Vec<_>>();
    let buckets = split_now_tasks(&context, commitments, &timezone, now, &current_day);

    let lane = build_task_lane(
        &context,
        &buckets,
        &all_open_tasks,
        &timezone,
        now,
        &current_day,
        Vec::new(),
    );

    assert!(lane.active.is_none());
    assert!(lane.active_items.is_empty());
    assert_eq!(
        lane.next_up
            .iter()
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Overdue task", "Today task"]
    );
    assert_eq!(
        lane.if_time_allows
            .iter()
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Backlog cleanup"]
    );
}

#[test]
fn default_task_lane_reserves_todoist_inbox_items_into_inbox() {
    let timezone = crate::services::timezone::ResolvedTimeZone::utc();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let context = CurrentContextV1::default();

    let due_inbox = commitment_fixture(
        "Inbox due today",
        Some(now + Duration::hours(2)),
        Some("todo"),
        json!({ "has_due_time": true, "is_inbox_project": true }),
    );
    let unscheduled_inbox = commitment_fixture(
        "Inbox unscheduled",
        None,
        Some("todo"),
        json!({ "is_inbox_project": true }),
    );
    let mut projected_task = commitment_fixture(
        "Projected task",
        Some(now + Duration::hours(3)),
        Some("todo"),
        json!({ "has_due_time": true }),
    );
    projected_task.project = Some("ops".to_string());

    let commitments = sort_commitments(
        vec![due_inbox, unscheduled_inbox, projected_task],
        &timezone,
        now,
    );
    let all_open_tasks = commitments.iter().map(now_task).collect::<Vec<_>>();
    let buckets = split_now_tasks(&context, commitments, &timezone, now, &current_day);

    let lane = build_task_lane(
        &context,
        &buckets,
        &all_open_tasks,
        &timezone,
        now,
        &current_day,
        Vec::new(),
    );

    assert_eq!(
        lane.next_up
            .iter()
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Projected task"]
    );
    assert_eq!(
        lane.inbox
            .iter()
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Inbox due today", "Inbox unscheduled"]
    );
    assert!(lane.if_time_allows.is_empty());
}

#[test]
fn commitments_used_does_not_pull_undated_or_future_tasks_into_next_up() {
    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let due_today_at = now + Duration::hours(1);
    let due_tomorrow_at = now + Duration::hours(3);
    let due_today = commitment_fixture(
        "Due today",
        Some(due_today_at),
        Some("todo"),
        json!({ "has_due_time": true }),
    );
    let tomorrow = commitment_fixture(
        "Due tomorrow",
        Some(due_tomorrow_at),
        Some("todo"),
        json!({ "has_due_time": true }),
    );
    let undated = commitment_fixture("Undated task", None, Some("todo"), json!({}));
    let commitments = sort_commitments(vec![undated, tomorrow, due_today], &timezone, now);
    let context = CurrentContextV1 {
        commitments_used: commitments
            .iter()
            .map(|commitment| commitment.id.as_ref().to_string())
            .collect(),
        ..Default::default()
    };

    let buckets = split_now_tasks(&context, commitments, &timezone, now, &current_day);

    assert_eq!(
        buckets
            .next_commitment
            .as_ref()
            .map(|task| task.text.as_str()),
        Some("Due today")
    );
    assert!(buckets.in_play.is_empty());
    assert_eq!(buckets.pullable.len(), 2);
    assert_eq!(buckets.pullable[0].text, "Due tomorrow");
    assert_eq!(buckets.pullable[1].text, "Undated task");
}

#[test]
fn completed_today_merges_provider_results_and_pending_local_completions() {
    let timezone = crate::services::timezone::ResolvedTimeZone::utc();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let open_commitment = commitment_fixture(
        "Reply to Dimitri",
        Some(now - Duration::hours(2)),
        Some("todo"),
        json!({ "labels": ["Urgent"] }),
    );
    let mut open_commitment = open_commitment;
    open_commitment.source_type = "todoist".to_string();
    open_commitment.source_id = Some("todoist_task_provider".to_string());

    let local_done = commitment_fixture("Finish weekly review", None, Some("todo"), json!({}));
    let mut local_done = local_done;
    local_done.status = CommitmentStatus::Done;
    local_done.resolved_at = Some(now - Duration::minutes(15));

    let optimistic_open = commitment_fixture("Call Apria", None, Some("todo"), json!({}));
    let mut optimistic_open = optimistic_open;
    optimistic_open.source_type = "todoist".to_string();
    optimistic_open.source_id = Some("todoist_task_optimistic".to_string());

    let provider_completed = vec![
        crate::services::integrations_todoist::TodoistCompletedTaskSnapshot {
            id: "task_provider".to_string(),
            content: "Reply to Dimitri".to_string(),
            labels: vec!["Urgent".to_string()],
            project_id: Some("proj_ops".to_string()),
            due: Some(crate::services::integrations_todoist::TodoistDue {
                date: Some("2026-03-16".to_string()),
                datetime: None,
            }),
            deadline: None,
            updated_at: Some("2026-03-16T07:00:00Z".to_string()),
            completed_at: Some("2026-03-16T07:00:00Z".to_string()),
        },
    ];
    let pending_writebacks = vec![WritebackOperationRecord {
        id: WritebackOperationId::new(),
        kind: WritebackOperationKind::TodoistCompleteTask,
        risk: WritebackRisk::Safe,
        status: WritebackStatus::Queued,
        target: WritebackTargetRef {
            family: IntegrationFamily::Tasks,
            provider_key: "todoist".to_string(),
            project_id: None,
            connection_id: None,
            external_id: Some("task_optimistic".to_string()),
        },
        requested_payload: json!({
            "commitment_id": optimistic_open.id.as_ref().to_string(),
        }),
        result_payload: None,
        provenance: Vec::new(),
        conflict_case_id: None,
        requested_by_node_id: "vel-local".to_string(),
        requested_at: now - Duration::minutes(5),
        applied_at: None,
        updated_at: now - Duration::minutes(5),
    }];

    let merged = merge_completed_today_commitments(
        &[open_commitment.clone(), optimistic_open.clone()],
        &[local_done.clone()],
        &[],
        &provider_completed,
        &pending_writebacks,
        current_day.start_ts,
        &current_day,
        now,
    );

    assert_eq!(
        merged
            .iter()
            .map(|item| item.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Call Apria", "Finish weekly review", "Reply to Dimitri"]
    );
    assert_eq!(merged[0].status, CommitmentStatus::Done);
    assert_eq!(
        merged[2].source_id.as_deref(),
        Some("todoist_task_provider")
    );
    assert_eq!(merged[2].metadata_json["labels"], json!(["Urgent"]));
}

#[test]
fn completed_today_matches_provider_results_against_cancelled_todoist_base() {
    let timezone = crate::services::timezone::ResolvedTimeZone::utc();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let mut cancelled = commitment_fixture(
        "Old local title",
        Some(now - Duration::hours(2)),
        Some("todo"),
        json!({
            "todoist_id": "task_completed",
            "missing_resolution": "todoist_sync_missing_from_active_tasks"
        }),
    );
    cancelled.status = CommitmentStatus::Cancelled;
    cancelled.source_type = "todoist".to_string();
    cancelled.source_id = Some("todoist_task_completed".to_string());

    let provider_completed = vec![
        crate::services::integrations_todoist::TodoistCompletedTaskSnapshot {
            id: "task_completed".to_string(),
            content: "Completed upstream".to_string(),
            labels: vec!["Deep".to_string()],
            project_id: Some("proj_ops".to_string()),
            due: None,
            deadline: None,
            updated_at: Some("2026-03-16T07:00:00Z".to_string()),
            completed_at: Some("2026-03-16T07:00:00Z".to_string()),
        },
    ];

    let merged = merge_completed_today_commitments(
        &[],
        &[],
        &[cancelled],
        &provider_completed,
        &[],
        current_day.start_ts,
        &current_day,
        now,
    );

    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].text, "Completed upstream");
    assert_eq!(merged[0].status, CommitmentStatus::Done);
    assert_eq!(
        merged[0].source_id.as_deref(),
        Some("todoist_task_completed")
    );
}

#[test]
fn completed_today_keeps_recent_previous_session_completions() {
    let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver").unwrap();
    let now = OffsetDateTime::parse(
        "2026-04-30T23:30:00Z",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();
    let completed_start_ts = current_day.start_ts - (24 * 60 * 60);
    let mut base = commitment_fixture(
        "Old local title",
        None,
        Some("todo"),
        json!({ "todoist_id": "task_late_evening" }),
    );
    base.status = CommitmentStatus::Cancelled;
    base.source_type = "todoist".to_string();
    base.source_id = Some("todoist_task_late_evening".to_string());
    let provider_completed = vec![
        crate::services::integrations_todoist::TodoistCompletedTaskSnapshot {
            id: "task_late_evening".to_string(),
            content: "Late evening completion".to_string(),
            labels: vec![],
            project_id: None,
            due: None,
            deadline: None,
            updated_at: Some("2026-04-30T03:01:00Z".to_string()),
            completed_at: Some("2026-04-30T03:01:00Z".to_string()),
        },
    ];

    let merged = merge_completed_today_commitments(
        &[],
        &[],
        &[base],
        &provider_completed,
        &[],
        completed_start_ts,
        &current_day,
        now,
    );

    assert_eq!(
        merged
            .iter()
            .map(|item| item.text.as_str())
            .collect::<Vec<_>>(),
        vec!["Late evening completion"]
    );
}

#[test]
fn completed_lane_due_label_is_done_even_when_due_date_is_past() {
    let timezone = crate::services::timezone::ResolvedTimeZone::utc();
    let now = fixed_now();
    let current_day = crate::services::timezone::current_day_window(&timezone, now).unwrap();

    let (label, is_overdue) = due_label_for_lane_item(
        Some(now - Duration::days(2)),
        None,
        "completed",
        &timezone,
        now,
        &current_day,
    );

    assert_eq!(label.as_deref(), Some("Done"));
    assert!(!is_overdue);
}

#[test]
fn risk_summary_normalizes_unrecognized_levels_to_unknown() {
    let summary = risk_summary("danger", Some(0.4));

    assert_eq!(summary.level, "unknown");
    assert_eq!(summary.label, "unknown · 40%");
}

#[test]
fn trust_readiness_warns_when_review_pressure_exists() {
    let freshness = NowFreshnessOutput {
        overall_status: "fresh".to_string(),
        sources: Vec::new(),
    };
    let review = ReviewSnapshot {
        open_action_count: 2,
        triage_count: 1,
        projects_needing_review: 0,
        pending_execution_reviews: 1,
    };

    let output = build_trust_readiness_from_parts(None, &freshness, &review, 1, 1, &[]);

    assert_eq!(output.level, "warn");
    assert_eq!(output.headline, "Review is pending");
    assert_eq!(output.review.pending_execution_reviews, 1);
    assert_eq!(output.review.conflict_count, 1);
}

#[test]
fn trust_readiness_surfaces_assistant_proposals_in_follow_through() {
    let item = ActionItem {
        id: "act_assistant_proposal_1".to_string().into(),
        surface: ActionSurface::Inbox,
        kind: ActionKind::Intervention,
        permission_mode: ActionPermissionMode::Blocked,
        scope_affinity: ActionScopeAffinity::Global,
        title: "Send the draft reply".to_string(),
        summary: "Gate: SAFE MODE keeps writeback disabled.".to_string(),
        project_id: None,
        project_label: None,
        project_family: None,
        state: ActionState::Active,
        rank: 79,
        surfaced_at: OffsetDateTime::UNIX_EPOCH,
        snoozed_until: None,
        evidence: vec![ActionEvidenceRef {
            source_kind: "assistant_proposal".to_string(),
            source_id: "act_intervention_intv_1".to_string(),
            label: "assistant staged action".to_string(),
            detail: Some("message_id=msg_1 permission_mode=blocked".to_string()),
        }],
        thread_route: None,
    };

    let follow_through = trust_follow_through_items(std::slice::from_ref(&item));
    assert_eq!(follow_through.len(), 1);
    assert_eq!(follow_through[0].id, item.id);
}

#[test]
fn build_nudge_bars_suppress_commitment_follow_through_items() {
    let overdue_item = ActionItem {
        id: "act_commitment_overdue_1".to_string().into(),
        surface: ActionSurface::Now,
        kind: ActionKind::NextStep,
        permission_mode: ActionPermissionMode::UserConfirm,
        scope_affinity: ActionScopeAffinity::Global,
        title: "Reply to overdue thread".to_string(),
        summary: "This commitment is overdue and should be handled or rescheduled.".to_string(),
        project_id: None,
        project_label: None,
        project_family: None,
        state: ActionState::Active,
        rank: 90,
        surfaced_at: OffsetDateTime::UNIX_EPOCH,
        snoozed_until: None,
        evidence: vec![ActionEvidenceRef {
            source_kind: "commitment".to_string(),
            source_id: "com_overdue_1".to_string(),
            label: "Reply to overdue thread".to_string(),
            detail: Some("todo".to_string()),
        }],
        thread_route: None,
    };
    let due_soon_item = ActionItem {
        id: "act_commitment_due_soon_1".to_string().into(),
        surface: ActionSurface::Now,
        kind: ActionKind::NextStep,
        permission_mode: ActionPermissionMode::UserConfirm,
        scope_affinity: ActionScopeAffinity::Global,
        title: "Prep for tomorrow".to_string(),
        summary: "This commitment is due within the next 24 hours.".to_string(),
        project_id: None,
        project_label: None,
        project_family: None,
        state: ActionState::Active,
        rank: 80,
        surfaced_at: OffsetDateTime::UNIX_EPOCH,
        snoozed_until: None,
        evidence: vec![ActionEvidenceRef {
            source_kind: "commitment".to_string(),
            source_id: "com_due_soon_1".to_string(),
            label: "Prep for tomorrow".to_string(),
            detail: Some("todo".to_string()),
        }],
        thread_route: None,
    };
    let ordinary_item = ActionItem {
        id: "act_follow_up_1".to_string().into(),
        surface: ActionSurface::Now,
        kind: ActionKind::NextStep,
        permission_mode: ActionPermissionMode::UserConfirm,
        scope_affinity: ActionScopeAffinity::Global,
        title: "Review morning plan".to_string(),
        summary: "A review request is ready.".to_string(),
        project_id: None,
        project_label: None,
        project_family: None,
        state: ActionState::Active,
        rank: 70,
        surfaced_at: OffsetDateTime::UNIX_EPOCH,
        snoozed_until: None,
        evidence: vec![ActionEvidenceRef {
            source_kind: "intervention".to_string(),
            source_id: "intv_1".to_string(),
            label: "review".to_string(),
            detail: None,
        }],
        thread_route: None,
    };

    let bars = build_nudge_bars(
        None,
        None,
        &[overdue_item, due_soon_item, ordinary_item.clone()],
        None,
    );

    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].title, ordinary_item.title);
}

#[test]
fn now_context_shape_parses_with_typed_context_migrator() {
    let context = json!({
        "computed_at": 1_700_000_000i64,
        "mode": "morning_mode",
        "morning_state": "underway",
        "meds_status": "pending",
        "attention_confidence": 0.9,
        "signals_used": ["sig_1"],
        "commitments_used": ["com_1"],
        "risk_used": ["risk_1"]
    });

    let typed = ContextMigrator::from_json_value(context).expect("context should parse");
    assert_eq!(typed.mode, "morning_mode");
    assert_eq!(typed.attention_confidence, Some(0.9));
}

#[test]
fn now_task_normalizes_todoist_inbox_project_to_none() {
    let mut commitment = commitment_fixture(
        "Message Connie",
        None,
        Some("todo"),
        json!({
            "is_inbox_project": true
        }),
    );
    commitment.project = Some("inbox".to_string());

    let task = now_task(&commitment);

    assert_eq!(task.project, None);
}

fn fixed_now() -> OffsetDateTime {
    time::Date::from_calendar_date(2026, Month::March, 16)
        .unwrap()
        .with_hms(8, 0, 0)
        .unwrap()
        .assume_utc()
}

fn commitment_fixture(
    text: &str,
    due_at: Option<OffsetDateTime>,
    kind: Option<&str>,
    metadata_json: JsonValue,
) -> Commitment {
    Commitment {
        id: CommitmentId::from(format!("com_{}", text.replace(' ', "_").to_lowercase())),
        text: text.to_string(),
        source_type: "todoist".to_string(),
        source_id: None,
        status: CommitmentStatus::Open,
        due_at,
        project: None,
        commitment_kind: kind.map(str::to_string),
        created_at: fixed_now() - Duration::hours(1),
        resolved_at: None,
        metadata_json,
    }
}
