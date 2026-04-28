use super::*;

pub(in crate::services::now) fn build_trust_readiness_from_parts(
    backup: Option<&vel_api_types::BackupTrustData>,
    freshness: &NowFreshnessOutput,
    review_snapshot: &ReviewSnapshot,
    pending_writeback_count: u32,
    conflict_count: u32,
    action_items: &[ActionItem],
) -> TrustReadinessOutput {
    let backup_level = backup
        .map(|value| match value.level {
            vel_api_types::BackupTrustLevelData::Ok => "ok",
            vel_api_types::BackupTrustLevelData::Warn => "warn",
            vel_api_types::BackupTrustLevelData::Fail => "fail",
        })
        .unwrap_or("warn");
    let freshness_level = match freshness.overall_status.as_str() {
        "fresh" => "ok",
        "stale" => "warn",
        "missing" | "degraded" => "warn",
        _ => "warn",
    };
    let review_level = if conflict_count > 0 || review_snapshot.pending_execution_reviews > 0 {
        "warn"
    } else {
        "ok"
    };
    let overall_level = fold_levels([backup_level, freshness_level, review_level]);

    let backup_facet = TrustReadinessFacetOutput {
        level: backup_level.to_string(),
        label: "Backup".to_string(),
        detail: backup
            .map(|value| {
                value
                    .guidance
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Backup trust is available.".to_string())
            })
            .unwrap_or_else(|| "Backup trust status is unavailable.".to_string()),
    };
    let freshness_facet = TrustReadinessFacetOutput {
        level: freshness_level.to_string(),
        label: "Freshness".to_string(),
        detail: match freshness.overall_status.as_str() {
            "fresh" => "Current context and integrations look fresh enough to trust.".to_string(),
            "stale" => "Some context inputs are stale and may need recovery.".to_string(),
            "missing" => "Some context inputs are missing and need recovery.".to_string(),
            _ => "Current context freshness is degraded.".to_string(),
        },
    };
    let review = TrustReadinessReviewOutput {
        open_action_count: review_snapshot.open_action_count,
        pending_execution_reviews: review_snapshot.pending_execution_reviews,
        pending_writeback_count,
        conflict_count,
    };

    let (headline, summary) = if overall_level == "fail" {
        (
            "Trust needs attention".to_string(),
            "Backup trust is not yet strong enough for risky maintenance.".to_string(),
        )
    } else if conflict_count > 0 || review_snapshot.pending_execution_reviews > 0 {
        (
            "Review is pending".to_string(),
            format!(
                "{} conflict(s) and {} supervised review(s) still need operator attention.",
                conflict_count, review_snapshot.pending_execution_reviews
            ),
        )
    } else if freshness_level == "warn" {
        (
            "Readiness is degraded".to_string(),
            "Some context inputs are stale enough that recovery may be needed before trusting the day plan."
                .to_string(),
        )
    } else {
        (
            "Ready".to_string(),
            "Backup, freshness, and review pressure look healthy enough for normal operation."
                .to_string(),
        )
    };

    let mut guidance = vec![backup_facet.detail.clone()];
    if freshness_level != "ok" {
        guidance.push(freshness_facet.detail.clone());
    }
    if review.pending_execution_reviews > 0 || review.conflict_count > 0 {
        guidance.push(
            "Review the remaining conflicts or supervised execution handoffs before risky actions."
                .to_string(),
        );
    }
    guidance.truncate(3);
    let follow_through = trust_follow_through_items(action_items);

    TrustReadinessOutput {
        level: overall_level.to_string(),
        headline,
        summary,
        backup: backup_facet,
        freshness: freshness_facet,
        review,
        guidance,
        follow_through,
    }
}

pub(in crate::services::now) fn trust_follow_through_items(
    action_items: &[ActionItem],
) -> Vec<ActionItem> {
    action_items
        .iter()
        .filter(|item| {
            matches!(
                item.kind,
                ActionKind::Recovery
                    | ActionKind::Freshness
                    | ActionKind::Review
                    | ActionKind::Conflict
            ) || (item.kind == ActionKind::Intervention
                && item
                    .evidence
                    .iter()
                    .any(|evidence| evidence.source_kind == "assistant_proposal"))
        })
        .take(3)
        .cloned()
        .collect()
}

pub(in crate::services::now) fn select_now_action_items(
    action_items: &[ActionItem],
    limit: usize,
) -> Vec<ActionItem> {
    let mut selected = Vec::new();

    for item in action_items {
        if item.surface == vel_core::ActionSurface::Now {
            selected.push(item.clone());
            if selected.len() >= limit {
                return selected;
            }
        }
    }

    for item in action_items {
        if selected.iter().any(|existing| existing.id == item.id) {
            continue;
        }
        selected.push(item.clone());
        if selected.len() >= limit {
            break;
        }
    }

    selected
}

pub(in crate::services::now) fn fold_levels<'a>(
    levels: impl IntoIterator<Item = &'a str>,
) -> &'a str {
    let mut current = "ok";
    for level in levels {
        current = match (current, level) {
            ("fail", _) | (_, "fail") => "fail",
            ("warn", _) | (_, "warn") => "warn",
            _ => "ok",
        };
    }
    current
}
