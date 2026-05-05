use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use time::OffsetDateTime;

use crate::{
    ActionItemData, CheckInCardData, CommitmentSchedulingProposalSummaryData, ConflictCaseData,
    CurrentContextReflowStatusData, DayPlanProposalData, PersonRecordData,
    PlanningProfileProposalSummaryData, ReflowCardData, ReviewSnapshotData, UnixSeconds,
    WritebackOperationData,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowLabelData {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowRiskSummaryData {
    pub level: String,
    pub score: Option<f64>,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowOverviewActionData {
    pub kind: String,
    pub title: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowOverviewTimelineEntryData {
    pub kind: String,
    pub title: String,
    pub timestamp: UnixSeconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowOverviewNudgeData {
    pub kind: String,
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowOverviewWhyStateData {
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowOverviewSuggestionData {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowHeaderBucketKindData {
    ThreadsByType,
    NeedsInput,
    NewNudges,
    SearchFilter,
    Snoozed,
    ReviewApply,
    Reflow,
    FollowUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowCountDisplayModeData {
    AlwaysShow,
    ShowNonzero,
    HiddenUntilActive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowThreadFilterTargetData {
    pub bucket: NowHeaderBucketKindData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowHeaderBucketData {
    pub kind: NowHeaderBucketKindData,
    pub count: u32,
    pub count_display: NowCountDisplayModeData,
    pub urgent: bool,
    pub route_target: NowThreadFilterTargetData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowHeaderData {
    pub title: String,
    #[serde(default)]
    pub buckets: Vec<NowHeaderBucketData>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowMeshSyncStateData {
    Synced,
    Stale,
    LocalOnly,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowRepairRouteTargetData {
    SettingsSync,
    SettingsLinking,
    SettingsRecovery,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowRepairRouteData {
    pub target: NowRepairRouteTargetData,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowMeshSummaryData {
    pub authority_node_id: String,
    pub authority_label: String,
    pub sync_state: NowMeshSyncStateData,
    pub linked_node_count: u32,
    pub queued_write_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sync_at: Option<UnixSeconds>,
    pub urgent: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair_route: Option<NowRepairRouteData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowStatusRowData {
    pub date_label: String,
    pub time_label: String,
    pub context_label: String,
    pub elapsed_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowContextLineData {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    pub fallback_used: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowNudgeBarKindData {
    Nudge,
    NeedsInput,
    ReviewRequest,
    ReflowProposal,
    ThreadContinuation,
    TrustWarning,
    FreshnessWarning,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowNudgeActionData {
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowNudgeBarData {
    pub id: String,
    pub kind: NowNudgeBarKindData,
    pub title: String,
    pub summary: String,
    pub urgent: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_thread_id: Option<String>,
    #[serde(default)]
    pub actions: Vec<NowNudgeActionData>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowTaskKindData {
    Task,
    Commitment,
    Event,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowTaskLaneItemData {
    pub id: String,
    pub task_kind: NowTaskKindData,
    pub text: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_thread_id: Option<String>,
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub due_at: Option<OffsetDateTime>,
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub deadline: Option<OffsetDateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_label: Option<String>,
    #[serde(default)]
    pub is_overdue: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline_label: Option<String>,
    #[serde(default)]
    pub deadline_passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowTaskLaneData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<NowTaskLaneItemData>,
    #[serde(default)]
    pub pending: Vec<NowTaskLaneItemData>,
    #[serde(default)]
    pub active_items: Vec<NowTaskLaneItemData>,
    #[serde(default)]
    pub next_up: Vec<NowTaskLaneItemData>,
    #[serde(default)]
    pub inbox: Vec<NowTaskLaneItemData>,
    #[serde(default)]
    pub if_time_allows: Vec<NowTaskLaneItemData>,
    #[serde(default)]
    pub completed: Vec<NowTaskLaneItemData>,
    #[serde(default)]
    pub recent_completed: Vec<NowTaskLaneItemData>,
    pub overflow_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowNextUpItemData {
    pub kind: NowTaskKindData,
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<NowTaskLaneItemData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NowProgressData {
    pub base_count: u32,
    pub completed_count: u32,
    pub backlog_count: u32,
    pub completed_ratio: f64,
    pub backlog_ratio: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NowDockedInputIntentData {
    Task,
    Url,
    Question,
    Note,
    Command,
    Continuation,
    Reflection,
    Scheduling,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowDockedInputData {
    #[serde(default)]
    pub supported_intents: Vec<NowDockedInputIntentData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_thread_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_capture_thread_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NowOverviewData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dominant_action: Option<NowOverviewActionData>,
    #[serde(default)]
    pub today_timeline: Vec<NowOverviewTimelineEntryData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_nudge: Option<NowOverviewNudgeData>,
    #[serde(default)]
    pub why_state: Vec<NowOverviewWhyStateData>,
    #[serde(default)]
    pub suggestions: Vec<NowOverviewSuggestionData>,
    #[serde(default)]
    pub decision_options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowSummaryData {
    pub mode: NowLabelData,
    pub phase: NowLabelData,
    pub meds: NowLabelData,
    pub risk: NowRiskSummaryData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowEventData {
    pub event_id: Option<String>,
    pub calendar_id: Option<String>,
    pub calendar_name: Option<String>,
    pub title: String,
    pub start_ts: UnixSeconds,
    pub end_ts: Option<UnixSeconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_url: Option<String>,
    pub location: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default)]
    pub attendees: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_provider: Option<String>,
    pub prep_minutes: Option<i64>,
    pub travel_minutes: Option<i64>,
    pub leave_by_ts: Option<UnixSeconds>,
    #[serde(default)]
    pub rescheduled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowCalendarEventRescheduleRequestData {
    pub event_id: String,
    pub calendar_id: Option<String>,
    pub start_ts: UnixSeconds,
    pub end_ts: Option<UnixSeconds>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowTaskData {
    pub id: String,
    pub text: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub source_type: String,
    #[serde(with = "time::serde::rfc3339::option")]
    pub due_at: Option<OffsetDateTime>,
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub deadline: Option<OffsetDateTime>,
    pub project: Option<String>,
    pub commitment_kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowScheduleData {
    pub empty_message: Option<String>,
    pub next_event: Option<NowEventData>,
    pub upcoming_events: Vec<NowEventData>,
    #[serde(default)]
    pub following_day_events: Vec<NowEventData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowTasksData {
    pub todoist: Vec<NowTaskData>,
    pub other_open: Vec<NowTaskData>,
    pub next_commitment: Option<NowTaskData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowAttentionData {
    pub state: NowLabelData,
    pub drift: NowLabelData,
    pub severity: NowLabelData,
    pub confidence: Option<f64>,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowSourceActivityData {
    pub label: String,
    pub timestamp: UnixSeconds,
    pub summary: JsonValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowSourcesData {
    pub git_activity: Option<NowSourceActivityData>,
    pub health: Option<NowSourceActivityData>,
    pub mood: Option<NowSourceActivityData>,
    pub pain: Option<NowSourceActivityData>,
    pub note_document: Option<NowSourceActivityData>,
    pub assistant_message: Option<NowSourceActivityData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowFreshnessEntryData {
    pub key: String,
    pub label: String,
    pub status: String,
    pub last_sync_at: Option<UnixSeconds>,
    pub age_seconds: Option<UnixSeconds>,
    pub guidance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowFreshnessData {
    pub overall_status: String,
    pub sources: Vec<NowFreshnessEntryData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SleepBoundaryData {
    pub session_date: String,
    pub active_start_ts: UnixSeconds,
    pub active_end_ts: UnixSeconds,
    pub fallback_start_ts: UnixSeconds,
    pub fallback_end_ts: UnixSeconds,
    pub source_kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_signal_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_signal_ts: Option<UnixSeconds>,
    pub confidence: String,
    pub fallback_used: bool,
    #[serde(default)]
    pub reasons: Vec<String>,
}

impl Default for SleepBoundaryData {
    fn default() -> Self {
        Self {
            session_date: String::new(),
            active_start_ts: 0,
            active_end_ts: 0,
            fallback_start_ts: 0,
            fallback_end_ts: 0,
            source_kind: "unknown".to_string(),
            source_ref: None,
            last_signal_kind: None,
            last_signal_ts: None,
            confidence: "unknown".to_string(),
            fallback_used: true,
            reasons: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustReadinessFacetData {
    pub level: String,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustReadinessReviewData {
    pub open_action_count: u32,
    pub pending_execution_reviews: u32,
    pub pending_writeback_count: u32,
    pub conflict_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustReadinessData {
    pub level: String,
    pub headline: String,
    pub summary: String,
    pub backup: TrustReadinessFacetData,
    pub freshness: TrustReadinessFacetData,
    pub review: TrustReadinessReviewData,
    #[serde(default)]
    pub guidance: Vec<String>,
    #[serde(default)]
    pub follow_through: Vec<ActionItemData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowDebugData {
    pub raw_context: JsonValue,
    pub signals_used: Vec<String>,
    pub commitments_used: Vec<String>,
    pub risk_used: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowData {
    pub computed_at: UnixSeconds,
    pub timezone: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<NowHeaderData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh_summary: Option<NowMeshSummaryData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_row: Option<NowStatusRowData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_line: Option<NowContextLineData>,
    #[serde(default)]
    pub nudge_bars: Vec<NowNudgeBarData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_lane: Option<NowTaskLaneData>,
    #[serde(default)]
    pub next_up_items: Vec<NowNextUpItemData>,
    #[serde(default)]
    pub progress: NowProgressData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub docked_input: Option<NowDockedInputData>,
    #[serde(default)]
    pub overview: NowOverviewData,
    pub summary: NowSummaryData,
    pub schedule: NowScheduleData,
    pub tasks: NowTasksData,
    pub attention: NowAttentionData,
    pub sources: NowSourcesData,
    pub freshness: NowFreshnessData,
    #[serde(default)]
    pub sleep_boundary: SleepBoundaryData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_readiness: Option<TrustReadinessData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planning_profile_summary: Option<PlanningProfileProposalSummaryData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitment_scheduling_summary: Option<CommitmentSchedulingProposalSummaryData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_in: Option<CheckInCardData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_plan: Option<DayPlanProposalData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reflow: Option<ReflowCardData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reflow_status: Option<CurrentContextReflowStatusData>,
    #[serde(default)]
    pub action_items: Vec<ActionItemData>,
    #[serde(default)]
    pub review_snapshot: ReviewSnapshotData,
    #[serde(default)]
    pub pending_writebacks: Vec<WritebackOperationData>,
    #[serde(default)]
    pub conflicts: Vec<ConflictCaseData>,
    #[serde(default)]
    pub people: Vec<PersonRecordData>,
    pub reasons: Vec<String>,
    pub debug: NowDebugData,
}
