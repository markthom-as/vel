use super::*;

#[derive(Debug, Clone)]
pub(in crate::services::now) struct IntegrationGuidanceOutput {
    pub(in crate::services::now) title: String,
    pub(in crate::services::now) detail: String,
}

#[derive(Debug, Clone)]
pub(in crate::services::now) struct CalendarStatusOutput {
    pub(in crate::services::now) connected: bool,
    pub(in crate::services::now) all_calendars_selected: bool,
    pub(in crate::services::now) any_selected: bool,
    pub(in crate::services::now) last_sync_at: Option<i64>,
    pub(in crate::services::now) last_sync_status: Option<String>,
    pub(in crate::services::now) guidance: Option<IntegrationGuidanceOutput>,
}

#[derive(Debug, Clone)]
pub(in crate::services::now) struct SyncStatusOutput {
    pub(in crate::services::now) last_sync_at: Option<i64>,
    pub(in crate::services::now) last_sync_status: Option<String>,
    pub(in crate::services::now) guidance: Option<IntegrationGuidanceOutput>,
}

#[derive(Debug, Clone)]
pub(in crate::services::now) struct IntegrationSnapshotOutput {
    pub(in crate::services::now) google_calendar: CalendarStatusOutput,
    pub(in crate::services::now) todoist: SyncStatusOutput,
    pub(in crate::services::now) activity: SyncStatusOutput,
    pub(in crate::services::now) messaging: SyncStatusOutput,
}

pub(in crate::services::now) fn schedule_empty_message(
    integrations: &IntegrationSnapshotOutput,
    no_upcoming_events: bool,
) -> Option<String> {
    if !no_upcoming_events {
        return None;
    }

    let calendar = &integrations.google_calendar;
    if !calendar.connected {
        return Some("Google Calendar is disconnected. Reconnect it in Settings.".to_string());
    }
    if !calendar.all_calendars_selected && !calendar.any_selected {
        return Some("No calendars are selected in Settings.".to_string());
    }

    Some("No upcoming calendar events in the current stream.".to_string())
}

pub(in crate::services::now) fn build_freshness(
    now_ts: i64,
    computed_at: i64,
    integrations: &IntegrationSnapshotOutput,
    calendar_selection: &integrations::GoogleCalendarSelectionFilter,
) -> NowFreshnessOutput {
    let mut sources = vec![NowFreshnessEntryOutput {
        key: "context".to_string(),
        label: "Context".to_string(),
        status: age_status(now_ts - computed_at).to_string(),
        last_sync_at: Some(computed_at),
        age_seconds: Some(now_ts - computed_at),
        guidance: None,
    }];
    sources.push(sync_freshness(
        now_ts,
        "calendar",
        "Calendar",
        integrations.google_calendar.last_sync_at,
        integrations.google_calendar.last_sync_status.as_deref(),
        integrations
            .google_calendar
            .guidance
            .as_ref()
            .map(|guidance| format!("{}: {}", guidance.title, guidance.detail)),
        (!calendar_selection.has_any_selected()).then_some(
            "No calendars are selected in Settings. Unchecked calendars are excluded from Vel context by default."
                .to_string(),
        ),
    ));
    sources.push(sync_freshness(
        now_ts,
        "todoist",
        "Todoist",
        integrations.todoist.last_sync_at,
        integrations.todoist.last_sync_status.as_deref(),
        integrations
            .todoist
            .guidance
            .as_ref()
            .map(|guidance| format!("{}: {}", guidance.title, guidance.detail)),
        None,
    ));
    sources.push(sync_freshness(
        now_ts,
        "activity",
        "Activity",
        integrations.activity.last_sync_at,
        integrations.activity.last_sync_status.as_deref(),
        integrations
            .activity
            .guidance
            .as_ref()
            .map(|guidance| format!("{}: {}", guidance.title, guidance.detail)),
        None,
    ));
    sources.push(sync_freshness(
        now_ts,
        "messaging",
        "Messaging",
        integrations.messaging.last_sync_at,
        integrations.messaging.last_sync_status.as_deref(),
        integrations
            .messaging
            .guidance
            .as_ref()
            .map(|guidance| format!("{}: {}", guidance.title, guidance.detail)),
        None,
    ));
    let overall_status = if sources
        .iter()
        .any(|entry| matches!(entry.status.as_str(), "error" | "stale" | "missing"))
    {
        "stale"
    } else if sources.iter().any(|entry| entry.status == "aging") {
        "aging"
    } else {
        "fresh"
    };
    NowFreshnessOutput {
        overall_status: overall_status.to_string(),
        sources,
    }
}

pub(in crate::services::now) fn sync_freshness(
    now_ts: i64,
    key: &str,
    label_text: &str,
    last_sync_at: Option<i64>,
    last_sync_status: Option<&str>,
    guidance: Option<String>,
    override_guidance: Option<String>,
) -> NowFreshnessEntryOutput {
    let age_seconds = last_sync_at.map(|timestamp| now_ts - timestamp);
    let status = if override_guidance.is_some() {
        "unchecked"
    } else {
        match last_sync_status {
            Some("error") => "error",
            Some("disconnected") => "disconnected",
            _ => age_seconds.map(age_status).unwrap_or("missing"),
        }
    };
    NowFreshnessEntryOutput {
        key: key.to_string(),
        label: label_text.to_string(),
        status: status.to_string(),
        last_sync_at,
        age_seconds,
        guidance: override_guidance.or(guidance),
    }
}

pub(in crate::services::now) fn age_status(age_seconds: i64) -> &'static str {
    if age_seconds <= 120 {
        "fresh"
    } else if age_seconds <= 600 {
        "aging"
    } else {
        "stale"
    }
}
