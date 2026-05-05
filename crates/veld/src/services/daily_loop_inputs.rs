use serde_json::Value as JsonValue;
use time::{Duration, OffsetDateTime};
use vel_config::AppConfig;
use vel_core::CommitmentStatus;
use vel_storage::{SignalRecord, Storage};

use crate::{errors::AppError, services::operator_queue};

#[derive(Debug, Clone)]
pub struct MorningInputSnapshot {
    pub summary: String,
    pub friction_callouts: Vec<vel_core::MorningFrictionCallout>,
}

pub async fn load_daily_loop_inputs(
    storage: &Storage,
    config: &AppConfig,
    session_date: &str,
) -> Result<MorningInputSnapshot, AppError> {
    let now = OffsetDateTime::now_utc();
    let calendar_window_end = now + Duration::hours(12);
    let open_commitments = storage
        .list_commitments(Some(CommitmentStatus::Open), None, None, 128)
        .await?;

    let today_tasks = open_commitments
        .iter()
        .filter(|commitment| {
            commitment
                .due_at
                .map(|due_at| due_at.date() <= now.date())
                .unwrap_or(false)
        })
        .take(3)
        .map(|commitment| commitment.text.clone())
        .collect::<Vec<_>>();

    let calendar_events = storage
        .list_signals_in_window(
            Some("calendar_event"),
            now.unix_timestamp(),
            calendar_window_end.unix_timestamp() + 1,
            64,
        )
        .await?
        .into_iter()
        .filter_map(calendar_event_title)
        .take(3)
        .map(|event| event.title)
        .collect::<Vec<_>>();

    let queue_snapshot = operator_queue::build_action_items(storage, config).await?;
    let mut seen = std::collections::HashSet::new();
    let friction_callouts = queue_snapshot
        .action_items
        .into_iter()
        .filter_map(|item| {
            let key = format!("{}:{}", item.kind, item.title);
            if !seen.insert(key) {
                return None;
            }
            Some(vel_core::MorningFrictionCallout {
                label: item.title,
                detail: item.summary,
            })
        })
        .take(2)
        .collect::<Vec<_>>();

    let schedule_sentence = if calendar_events.is_empty() {
        "No scheduled events are in the next 12 hours.".to_string()
    } else {
        format!("Next 12 hours: {}.", calendar_events.join(", "))
    };
    let task_sentence = if today_tasks.is_empty() {
        "Tasks due today/overdue are clear.".to_string()
    } else {
        format!("Today and overdue tasks: {}.", today_tasks.join(", "))
    };
    let friction_sentence = if friction_callouts.is_empty() {
        "No major friction callouts are active right now.".to_string()
    } else {
        format!(
            "Main friction: {}.",
            friction_callouts
                .iter()
                .map(|callout| callout.label.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    };

    let summary = format!(
        "Morning overview for {session_date}. {schedule_sentence} {task_sentence} {friction_sentence}"
    );

    Ok(MorningInputSnapshot {
        summary,
        friction_callouts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vel_storage::CommitmentInsert;

    #[tokio::test]
    async fn daily_loop_inputs_include_due_local_commitments() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .insert_commitment(CommitmentInsert {
                text: "Run local planning task".to_string(),
                source_type: "local".to_string(),
                source_id: String::new(),
                status: CommitmentStatus::Open,
                due_at: Some(OffsetDateTime::now_utc()),
                project: Some("Vel".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(JsonValue::Object(Default::default())),
            })
            .await
            .unwrap();

        let snapshot = load_daily_loop_inputs(&storage, &AppConfig::default(), "2026-05-05")
            .await
            .unwrap();

        assert!(snapshot
            .summary
            .contains("Today and overdue tasks: Run local planning task."));
    }
}

#[derive(Debug, Clone)]
struct CalendarEventTitle {
    title: String,
}

fn calendar_event_title(signal: SignalRecord) -> Option<CalendarEventTitle> {
    let payload = signal.payload_json;
    let title = payload.get("title")?.as_str()?.trim();
    let _ = json_i64(&payload, "start")?;
    if title.is_empty() {
        return None;
    }
    Some(CalendarEventTitle {
        title: title.to_string(),
    })
}

fn json_i64(value: &JsonValue, key: &str) -> Option<i64> {
    value.get(key).and_then(|entry| {
        entry
            .as_i64()
            .or_else(|| entry.as_str().and_then(|text| text.parse::<i64>().ok()))
    })
}
