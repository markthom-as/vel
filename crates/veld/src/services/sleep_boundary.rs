use serde_json::{json, Value as JsonValue};
use time::OffsetDateTime;
use vel_storage::{SignalRecord, Storage};

use crate::{
    errors::AppError,
    services::timezone::{CurrentDayWindow, ResolvedTimeZone},
};

pub const DAY_BOUNDARY_SIGNAL_PREFIX: &str = "day_boundary:";
const LOOKBACK_SECONDS: i64 = 72 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayBoundarySignalKind {
    Wake,
    BedtimeIntent,
    AlarmDismissed,
    AlarmSnoozed,
    SleepSampleObserved,
    ManualBoundaryCorrection,
}

impl DayBoundarySignalKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Wake => "wake",
            Self::BedtimeIntent => "bedtime_intent",
            Self::AlarmDismissed => "alarm_dismissed",
            Self::AlarmSnoozed => "alarm_snoozed",
            Self::SleepSampleObserved => "sleep_sample_observed",
            Self::ManualBoundaryCorrection => "manual_boundary_correction",
        }
    }

    pub fn signal_type(&self) -> String {
        format!("{DAY_BOUNDARY_SIGNAL_PREFIX}{}", self.as_str())
    }

    pub fn from_input(value: &str) -> Result<Self, AppError> {
        let normalized = value.trim().to_lowercase().replace([' ', '-'], "_");
        match normalized.as_str() {
            "wake" | "waking_up" => Ok(Self::Wake),
            "bedtime" | "bedtime_intent" | "going_to_bed" => Ok(Self::BedtimeIntent),
            "alarm_dismissed" | "alarm_stopped" | "alarm_stop" => Ok(Self::AlarmDismissed),
            "alarm_snoozed" | "snooze" => Ok(Self::AlarmSnoozed),
            "sleep_sample" | "sleep_sample_observed" => Ok(Self::SleepSampleObserved),
            "manual_boundary_correction" | "boundary_correction" => {
                Ok(Self::ManualBoundaryCorrection)
            }
            _ => Err(AppError::bad_request(
                "signal_kind must be one of wake, bedtime_intent, alarm_dismissed, alarm_snoozed, sleep_sample_observed, or manual_boundary_correction",
            )),
        }
    }

    fn from_signal_type(value: &str) -> Option<Self> {
        let kind = value.strip_prefix(DAY_BOUNDARY_SIGNAL_PREFIX)?;
        Self::from_input(kind).ok()
    }

    fn starts_day(&self) -> bool {
        matches!(self, Self::Wake | Self::AlarmDismissed)
    }

    fn ends_day(&self) -> bool {
        matches!(self, Self::BedtimeIntent | Self::SleepSampleObserved)
    }
}

#[derive(Debug, Clone)]
pub struct DayBoundarySignalInput {
    pub note: Option<String>,
    pub observed_at: Option<i64>,
    pub source_device: Option<String>,
    pub source_api: Option<String>,
    pub source_ref: Option<String>,
    pub context: Option<JsonValue>,
}

#[derive(Debug, Clone)]
pub struct SleepBoundaryOutput {
    pub session_date: String,
    pub active_start_ts: i64,
    pub active_end_ts: i64,
    pub fallback_start_ts: i64,
    pub fallback_end_ts: i64,
    pub source_kind: String,
    pub source_ref: Option<String>,
    pub last_signal_kind: Option<String>,
    pub last_signal_ts: Option<i64>,
    pub confidence: String,
    pub fallback_used: bool,
    pub reasons: Vec<String>,
}

pub fn normalize_signal_kind(value: &str) -> Result<DayBoundarySignalKind, AppError> {
    DayBoundarySignalKind::from_input(value)
}

pub async fn current_sleep_boundary(
    storage: &Storage,
    timezone: &ResolvedTimeZone,
    now: OffsetDateTime,
    fallback: &CurrentDayWindow,
) -> Result<SleepBoundaryOutput, AppError> {
    let since = (fallback.start_ts - LOOKBACK_SECONDS).max(0);
    let mut signals = storage
        .list_signals(None, Some(since), 500)
        .await?
        .into_iter()
        .filter_map(boundary_signal)
        .filter(|signal| signal.record.timestamp <= now.unix_timestamp())
        .collect::<Vec<_>>();
    signals.sort_by_key(|signal| signal.record.timestamp);

    Ok(resolve_sleep_boundary(
        timezone,
        fallback,
        now.unix_timestamp(),
        &signals,
    ))
}

fn resolve_sleep_boundary(
    timezone: &ResolvedTimeZone,
    fallback: &CurrentDayWindow,
    now_ts: i64,
    signals: &[BoundarySignal],
) -> SleepBoundaryOutput {
    if let Some(correction) = signals
        .iter()
        .rev()
        .find(|signal| signal.kind == DayBoundarySignalKind::ManualBoundaryCorrection)
    {
        if let Some(output) = manual_correction_output(timezone, fallback, correction) {
            return output;
        }
    }

    let latest = signals.last();
    let latest_start = signals
        .iter()
        .rev()
        .find(|signal| signal.kind.starts_day())
        .map(|signal| signal.record.timestamp);
    let latest_end = signals
        .iter()
        .rev()
        .find(|signal| signal.kind.ends_day())
        .map(|signal| signal.record.timestamp);

    let mut active_start_ts = fallback.start_ts;
    let mut active_end_ts = fallback.end_ts;
    let mut source_kind = "fallback_rollover".to_string();
    let mut source_ref = None;
    let mut confidence = "fallback".to_string();
    let mut fallback_used = true;
    let mut reasons = vec![format!(
        "Fallback current-day window uses the configured {}:00 local rollover.",
        crate::services::timezone::CURRENT_DAY_ROLLOVER_HOUR
    )];

    if let Some(start_ts) = latest_start {
        if start_ts >= fallback.start_ts - LOOKBACK_SECONDS && start_ts <= now_ts {
            active_start_ts = start_ts;
            source_kind = "explicit_wake".to_string();
            source_ref = signals
                .iter()
                .rev()
                .find(|signal| signal.kind.starts_day())
                .and_then(|signal| signal.record.source_ref.clone());
            confidence = "explicit".to_string();
            fallback_used = false;
            reasons.push(
                "Explicit wake/alarm-dismissal signal moved the active day start.".to_string(),
            );
        }
    }

    if let Some(end_ts) = latest_end {
        if end_ts >= active_start_ts && end_ts <= now_ts {
            active_end_ts = end_ts;
            source_kind = "explicit_bedtime".to_string();
            source_ref = signals
                .iter()
                .rev()
                .find(|signal| signal.kind.ends_day())
                .and_then(|signal| signal.record.source_ref.clone());
            confidence = "explicit".to_string();
            fallback_used = false;
            reasons.push(
                "Explicit bedtime or observed sleep signal moved the active day end.".to_string(),
            );
        }
    }

    if active_end_ts <= active_start_ts {
        active_end_ts = fallback.end_ts;
        reasons.push(
            "Boundary end was not after start, so fallback end remained in force.".to_string(),
        );
    }

    SleepBoundaryOutput {
        session_date: session_date_for_start(timezone, active_start_ts)
            .unwrap_or_else(|| fallback.session_date.clone()),
        active_start_ts,
        active_end_ts,
        fallback_start_ts: fallback.start_ts,
        fallback_end_ts: fallback.end_ts,
        source_kind,
        source_ref,
        last_signal_kind: latest.map(|signal| signal.kind.as_str().to_string()),
        last_signal_ts: latest.map(|signal| signal.record.timestamp),
        confidence,
        fallback_used,
        reasons,
    }
}

fn manual_correction_output(
    timezone: &ResolvedTimeZone,
    fallback: &CurrentDayWindow,
    signal: &BoundarySignal,
) -> Option<SleepBoundaryOutput> {
    let active_start_ts = signal
        .record
        .payload_json
        .get("active_start_ts")
        .and_then(JsonValue::as_i64)?;
    let active_end_ts = signal
        .record
        .payload_json
        .get("active_end_ts")
        .and_then(JsonValue::as_i64)
        .filter(|value| *value > active_start_ts)
        .unwrap_or(fallback.end_ts);
    let session_date = signal
        .record
        .payload_json
        .get("session_date")
        .and_then(JsonValue::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| session_date_for_start(timezone, active_start_ts))
        .unwrap_or_else(|| fallback.session_date.clone());

    Some(SleepBoundaryOutput {
        session_date,
        active_start_ts,
        active_end_ts,
        fallback_start_ts: fallback.start_ts,
        fallback_end_ts: fallback.end_ts,
        source_kind: "manual_boundary_correction".to_string(),
        source_ref: signal.record.source_ref.clone(),
        last_signal_kind: Some(signal.kind.as_str().to_string()),
        last_signal_ts: Some(signal.record.timestamp),
        confidence: "operator_corrected".to_string(),
        fallback_used: false,
        reasons: vec![
            "Manual boundary correction overrides Apple and fallback day-boundary evidence."
                .to_string(),
        ],
    })
}

fn session_date_for_start(timezone: &ResolvedTimeZone, start_ts: i64) -> Option<String> {
    let value = OffsetDateTime::from_unix_timestamp(start_ts).ok()?;
    Some(crate::services::timezone::local_date_string(
        timezone, value,
    ))
}

#[derive(Debug, Clone)]
struct BoundarySignal {
    kind: DayBoundarySignalKind,
    record: SignalRecord,
}

fn boundary_signal(record: SignalRecord) -> Option<BoundarySignal> {
    let kind = DayBoundarySignalKind::from_signal_type(&record.signal_type)?;
    Some(BoundarySignal { kind, record })
}

pub fn signal_payload(
    input: &DayBoundarySignalInput,
    normalized_kind: &DayBoundarySignalKind,
) -> JsonValue {
    let mut payload = json!({
        "signal_kind": normalized_kind.as_str(),
        "note": input.note,
        "observed_at": input.observed_at,
        "source_device": input.source_device,
        "source_api": input.source_api,
        "source_ref": input.source_ref,
        "context": input.context,
    });
    if let Some(context) = input.context.as_ref().and_then(JsonValue::as_object) {
        for key in ["active_start_ts", "active_end_ts", "session_date"] {
            if let Some(value) = context.get(key) {
                payload[key] = value.clone();
            }
        }
    }
    payload
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use time::macros::datetime;

    fn signal(
        kind: DayBoundarySignalKind,
        timestamp: i64,
        payload_json: JsonValue,
    ) -> BoundarySignal {
        BoundarySignal {
            kind: kind.clone(),
            record: SignalRecord {
                signal_id: format!("sig_{timestamp}"),
                signal_type: kind.signal_type(),
                source: "vel".to_string(),
                source_ref: Some(format!("source_{timestamp}")),
                timestamp,
                payload_json,
                created_at: timestamp,
            },
        }
    }

    fn fallback() -> CurrentDayWindow {
        CurrentDayWindow {
            start_ts: datetime!(2026-05-05 10:00:00 UTC).unix_timestamp(),
            end_ts: datetime!(2026-05-06 10:00:00 UTC).unix_timestamp(),
            session_date: "2026-05-05".to_string(),
        }
    }

    #[test]
    fn explicit_wake_moves_active_boundary_start() {
        let timezone = ResolvedTimeZone::parse("America/Denver").unwrap();
        let wake_ts = datetime!(2026-05-05 13:15:00 UTC).unix_timestamp();
        let output = resolve_sleep_boundary(
            &timezone,
            &fallback(),
            datetime!(2026-05-05 16:00:00 UTC).unix_timestamp(),
            &[signal(DayBoundarySignalKind::Wake, wake_ts, json!({}))],
        );

        assert_eq!(output.active_start_ts, wake_ts);
        assert_eq!(output.source_kind, "explicit_wake");
        assert!(!output.fallback_used);
    }

    #[test]
    fn bedtime_intent_moves_active_boundary_end() {
        let timezone = ResolvedTimeZone::parse("America/Denver").unwrap();
        let wake_ts = datetime!(2026-05-05 13:15:00 UTC).unix_timestamp();
        let bedtime_ts = datetime!(2026-05-06 05:30:00 UTC).unix_timestamp();
        let output = resolve_sleep_boundary(
            &timezone,
            &fallback(),
            datetime!(2026-05-06 06:00:00 UTC).unix_timestamp(),
            &[
                signal(DayBoundarySignalKind::Wake, wake_ts, json!({})),
                signal(DayBoundarySignalKind::BedtimeIntent, bedtime_ts, json!({})),
            ],
        );

        assert_eq!(output.active_start_ts, wake_ts);
        assert_eq!(output.active_end_ts, bedtime_ts);
        assert_eq!(output.source_kind, "explicit_bedtime");
        assert!(!output.fallback_used);
    }

    #[test]
    fn manual_correction_overrides_later_sleep_evidence() {
        let timezone = ResolvedTimeZone::parse("America/Denver").unwrap();
        let corrected_start = datetime!(2026-05-05 12:30:00 UTC).unix_timestamp();
        let corrected_end = datetime!(2026-05-06 06:30:00 UTC).unix_timestamp();
        let correction = signal(
            DayBoundarySignalKind::ManualBoundaryCorrection,
            datetime!(2026-05-06 06:45:00 UTC).unix_timestamp(),
            json!({
                "active_start_ts": corrected_start,
                "active_end_ts": corrected_end,
                "session_date": "2026-05-05"
            }),
        );
        let output = resolve_sleep_boundary(
            &timezone,
            &fallback(),
            datetime!(2026-05-06 07:00:00 UTC).unix_timestamp(),
            &[
                signal(
                    DayBoundarySignalKind::SleepSampleObserved,
                    datetime!(2026-05-06 05:30:00 UTC).unix_timestamp(),
                    json!({}),
                ),
                correction,
            ],
        );

        assert_eq!(output.active_start_ts, corrected_start);
        assert_eq!(output.active_end_ts, corrected_end);
        assert_eq!(output.source_kind, "manual_boundary_correction");
        assert_eq!(output.confidence, "operator_corrected");
    }
}
