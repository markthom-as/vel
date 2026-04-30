use vel_core::ActionItem;
use vel_storage::NudgeRecord;

const MEDS_NOT_LOGGED_NUDGE_TYPE: &str = "meds_not_logged";

pub fn is_commitment_linked_nudge(nudge: &NudgeRecord) -> bool {
    nudge
        .related_commitment_id
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty())
}

pub fn is_retired_nudge(nudge: &NudgeRecord) -> bool {
    is_commitment_linked_nudge(nudge) || nudge.nudge_type == MEDS_NOT_LOGGED_NUDGE_TYPE
}

pub fn is_commitment_action_item(item: &ActionItem) -> bool {
    item.evidence
        .iter()
        .any(|evidence| evidence.source_kind == "commitment")
}
