use super::*;

pub(in crate::services::now) fn label(key: &str, text: &str) -> NowLabelOutput {
    NowLabelOutput {
        key: key.to_string(),
        label: text.to_string(),
    }
}

pub(in crate::services::now) fn label_for_mode(value: &str) -> NowLabelOutput {
    match value {
        "meeting_mode" => label(value, "Meeting prep"),
        "commute_mode" => label(value, "Commute"),
        "morning_mode" => label(value, "Morning"),
        "day_mode" => label(value, "Day"),
        _ => label(value, "Unknown"),
    }
}

pub(in crate::services::now) fn label_for_phase(value: &str) -> NowLabelOutput {
    match value {
        "awake_unstarted" => label(value, "Not started"),
        "underway" => label(value, "Underway"),
        "engaged" => label(value, "Engaged"),
        "at_risk" => label(value, "At risk"),
        "inactive" => label(value, "Inactive"),
        _ => label(value, "Unknown"),
    }
}

pub(in crate::services::now) fn label_for_meds(value: &str) -> NowLabelOutput {
    match value {
        "pending" => label(value, "Pending"),
        "done" => label(value, "Done"),
        "none" => label(value, "None"),
        _ => label(value, "Unknown"),
    }
}

pub(in crate::services::now) fn label_for_attention(value: &str) -> NowLabelOutput {
    match value {
        "on_task" => label(value, "On task"),
        "distracted" => label(value, "Distracted"),
        "unknown" => label(value, "Unknown"),
        _ => label(value, value),
    }
}

pub(in crate::services::now) fn label_for_drift(value: &str) -> NowLabelOutput {
    match value {
        "morning_drift" => label(value, "Morning drift"),
        "prep_drift" => label(value, "Prep drift"),
        "none" => label(value, "None"),
        _ => label(value, value),
    }
}

pub(in crate::services::now) fn label_for_severity(value: &str) -> NowLabelOutput {
    match value {
        "gentle" => label(value, "Gentle"),
        "warning" => label(value, "Warning"),
        "danger" => label(value, "Danger"),
        "none" => label(value, "None"),
        _ => label(value, value),
    }
}

pub(in crate::services::now) fn risk_summary(
    level: &str,
    score: Option<f64>,
) -> NowRiskSummaryOutput {
    let normalized_level = normalize_risk_level(level);
    let label = match score {
        Some(score) => format!("{normalized_level} · {}%", (score * 100.0).round() as i64),
        None => normalized_level.to_string(),
    };
    NowRiskSummaryOutput {
        level: normalized_level.to_string(),
        score,
        label,
    }
}
