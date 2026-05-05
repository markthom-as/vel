use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;
use vel_core::ProjectId;

use crate::{
    ActionEvidenceRefData, AssistantContextData, AvailableActionData, ThreadContinuationData,
    UnixSeconds,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationData {
    pub id: String,
    pub title: Option<String>,
    pub kind: String,
    pub pinned: bool,
    pub archived: bool,
    #[serde(default)]
    pub call_mode_active: bool,
    pub created_at: UnixSeconds,
    pub updated_at: UnixSeconds,
    #[serde(default)]
    pub message_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_message_at: Option<UnixSeconds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continuation: Option<ConversationContinuationData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationContinuationData {
    pub thread_id: String,
    pub thread_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle_stage: Option<String>,
    pub continuation: ThreadContinuationData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationCreateRequest {
    pub title: Option<String>,
    #[serde(default = "default_conversation_kind")]
    pub kind: String,
}

fn default_conversation_kind() -> String {
    "general".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationUpdateRequest {
    pub title: Option<String>,
    pub pinned: Option<bool>,
    pub archived: Option<bool>,
    pub call_mode_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageData {
    pub id: String,
    pub conversation_id: String,
    pub role: String,
    pub kind: String,
    pub content: JsonValue,
    pub status: Option<String>,
    pub importance: Option<String>,
    pub created_at: UnixSeconds,
    pub updated_at: Option<UnixSeconds>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssistantTurnStatusData {
    Started,
    Completed,
    Failed,
    Canceled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantTurnData {
    pub id: String,
    pub conversation_id: String,
    pub user_message_id: String,
    pub status: AssistantTurnStatusData,
    pub retryable: bool,
    pub started_at: UnixSeconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<UnixSeconds>,
    #[serde(default)]
    pub tool_call_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMessageResponse {
    pub user_message: MessageData,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant_message: Option<MessageData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant_error: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub assistant_error_retryable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant_turn: Option<AssistantTurnData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_readiness: Option<ChatReadinessData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant_context: Option<AssistantContextData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageCreateRequest {
    pub role: String,
    pub kind: String,
    pub content: JsonValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboxItemData {
    pub id: String,
    pub message_id: String,
    pub kind: String,
    pub state: String,
    pub surfaced_at: UnixSeconds,
    pub snoozed_until: Option<UnixSeconds>,
    pub confidence: Option<f64>,
    #[serde(default)]
    pub conversation_id: Option<String>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub project_id: Option<ProjectId>,
    #[serde(default)]
    pub project_label: Option<String>,
    #[serde(default)]
    pub available_actions: Vec<AvailableActionData>,
    #[serde(default)]
    pub evidence: Vec<ActionEvidenceRefData>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatReadinessData {
    pub status: String,
    pub summary: String,
    #[serde(default)]
    pub checks: Vec<ChatReadinessCheckData>,
    #[serde(default)]
    pub repair_actions: Vec<ChatReadinessRepairActionData>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatReadinessCheckData {
    pub code: String,
    pub label: String,
    pub status: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatReadinessRepairActionData {
    pub kind: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterventionActionData {
    pub id: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebSettingsData {
    #[serde(default = "default_web_settings_dense_rows")]
    pub dense_rows: bool,
    #[serde(default = "default_web_settings_tabular_numbers")]
    pub tabular_numbers: bool,
    #[serde(default)]
    pub reduced_motion: bool,
    #[serde(default = "default_web_settings_strong_focus")]
    pub strong_focus: bool,
    #[serde(default = "default_web_settings_docked_action_bar")]
    pub docked_action_bar: bool,
    #[serde(default)]
    pub semantic_aliases: BTreeMap<String, BTreeMap<String, String>>,
}

impl Default for WebSettingsData {
    fn default() -> Self {
        Self {
            dense_rows: default_web_settings_dense_rows(),
            tabular_numbers: default_web_settings_tabular_numbers(),
            reduced_motion: false,
            strong_focus: default_web_settings_strong_focus(),
            docked_action_bar: default_web_settings_docked_action_bar(),
            semantic_aliases: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmProfileHealthData {
    pub profile_id: String,
    pub healthy: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmProfileHandshakeRequestData {
    pub profile_id: Option<String>,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub context_window: Option<u32>,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmOpenAiOauthLaunchRequestData {
    pub profile_id: Option<String>,
    pub base_url: String,
}

fn default_web_settings_dense_rows() -> bool {
    true
}

fn default_web_settings_tabular_numbers() -> bool {
    true
}

fn default_web_settings_strong_focus() -> bool {
    true
}

fn default_web_settings_docked_action_bar() -> bool {
    true
}
