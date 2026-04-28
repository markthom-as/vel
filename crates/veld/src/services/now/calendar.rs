use super::*;

pub(in crate::services::now) const NOW_CALENDAR_OVERRIDES_KEY: &str = "now_calendar_overrides";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(in crate::services::now) struct CalendarOverrideSettings {
    #[serde(default)]
    pub(in crate::services::now) overrides: Vec<CalendarOverrideRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::services::now) struct CalendarOverrideRecord {
    pub(in crate::services::now) event_id: String,
    pub(in crate::services::now) calendar_id: Option<String>,
    pub(in crate::services::now) start_ts: i64,
    pub(in crate::services::now) end_ts: Option<i64>,
    pub(in crate::services::now) updated_at: i64,
}

pub(in crate::services::now) fn event_overlaps_current_day(
    event: &NowEventOutput,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> bool {
    event.start_ts < current_day.end_ts
        && event.end_ts.unwrap_or(event.start_ts) >= current_day.start_ts
        && event_is_relevant(event)
}

pub(in crate::services::now) fn sort_now_events(events: &mut [NowEventOutput]) {
    events.sort_by(|left, right| {
        left.all_day
            .cmp(&right.all_day)
            .reverse()
            .then_with(|| left.start_ts.cmp(&right.start_ts))
            .then_with(|| left.title.cmp(&right.title))
    });
}

pub(in crate::services::now) fn event_is_relevant(event: &NowEventOutput) -> bool {
    let transparency = event.transparency.as_deref().unwrap_or_default();
    let response_status = event.response_status.as_deref().unwrap_or_default();
    let status = event.status.as_deref().unwrap_or_default();
    !transparency.eq_ignore_ascii_case("transparent")
        && !transparency.eq_ignore_ascii_case("free")
        && !response_status.eq_ignore_ascii_case("declined")
        && !status.eq_ignore_ascii_case("cancelled")
}

pub(in crate::services::now) fn calendar_event_from_signal(
    signal: SignalRecord,
    override_settings: &CalendarOverrideSettings,
) -> Option<NowEventOutput> {
    if signal.signal_type != "calendar_event" {
        return None;
    }
    let payload = signal.payload_json;
    let original_start_ts = payload
        .get("start")?
        .as_i64()
        .or_else(|| payload.get("start_ts")?.as_i64())?;
    let event_id = payload
        .get("event_id")
        .and_then(|value| value.as_str())
        .map(str::to_string);
    let calendar_id = payload
        .get("calendar_id")
        .and_then(|value| value.as_str())
        .map(str::to_string);
    let event_override = event_id.as_deref().and_then(|event_id| {
        find_calendar_override(override_settings, event_id, calendar_id.as_deref())
    });
    let start_ts = event_override
        .map(|record| record.start_ts)
        .unwrap_or(original_start_ts);
    let title = payload
        .get("title")
        .and_then(|value| value.as_str())
        .unwrap_or("Untitled event")
        .to_string();
    let payload_end_ts = payload.get("end").and_then(|value| value.as_i64());
    let end_ts = event_override.and_then(|record| record.end_ts).or_else(|| {
        payload_end_ts.map(|original_end_ts| {
            let duration = original_end_ts - original_start_ts;
            start_ts + duration.max(0)
        })
    });
    let notes = payload
        .get("description")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let attendees = payload
        .get("attendees")
        .and_then(|value| value.as_array())
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let travel_minutes = payload
        .get("travel_minutes")
        .and_then(|value| value.as_i64());
    Some(NowEventOutput {
        event_id,
        calendar_id,
        calendar_name: payload
            .get("calendar_name")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        title,
        start_ts,
        end_ts,
        all_day: payload
            .get("all_day")
            .and_then(|value| value.as_bool())
            .unwrap_or(false),
        event_url: payload
            .get("url")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        attachment_url: payload
            .get("attachment_url")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        location: payload
            .get("location")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        notes,
        attendees,
        video_url: payload
            .get("video_url")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        video_provider: payload
            .get("video_provider")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned),
        status: payload
            .get("status")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        transparency: payload
            .get("transparency")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        response_status: payload
            .get("response_status")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        prep_minutes: payload.get("prep_minutes").and_then(|value| value.as_i64()),
        travel_minutes,
        leave_by_ts: travel_minutes.map(|minutes| start_ts - (minutes * 60)),
        rescheduled: event_override.is_some(),
    })
}

pub(in crate::services::now) fn find_calendar_override<'a>(
    settings: &'a CalendarOverrideSettings,
    event_id: &str,
    calendar_id: Option<&str>,
) -> Option<&'a CalendarOverrideRecord> {
    settings
        .overrides
        .iter()
        .find(|record| record.event_id == event_id && record.calendar_id.as_deref() == calendar_id)
}

pub(in crate::services::now) async fn load_calendar_override_settings(
    storage: &Storage,
) -> Result<CalendarOverrideSettings, AppError> {
    let all = storage.get_all_settings().await?;
    match all.get(NOW_CALENDAR_OVERRIDES_KEY) {
        Some(value) => serde_json::from_value(value.clone()).map_err(|error| {
            AppError::internal(format!("deserialize calendar override settings: {error}"))
        }),
        None => Ok(CalendarOverrideSettings::default()),
    }
}

pub(in crate::services::now) async fn save_calendar_override_settings(
    storage: &Storage,
    settings: &CalendarOverrideSettings,
) -> Result<(), AppError> {
    let value = serde_json::to_value(settings).map_err(|error| {
        AppError::internal(format!("serialize calendar override settings: {error}"))
    })?;
    storage
        .set_setting(NOW_CALENDAR_OVERRIDES_KEY, &value)
        .await?;
    Ok(())
}
