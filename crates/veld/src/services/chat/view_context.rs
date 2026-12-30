//! Read-only resolution of a single explicitly attached UI context.
//! The operator chat route has no per-tenant Project/ActionItem grant. Do not
//! infer one: only the conversation already selected by this turn can be read.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use vel_api_types::{
    ActionPermissionModeData, AssistantEntryAttachmentData, AssistantEntryAttachmentKindData,
    AvailableActionData,
};
use vel_storage::Storage;

use crate::errors::AppError;

const SCHEMA: &str = "vel.view-context.v1";
const MAX_CONTEXT_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum View {
    Now,
    Threads,
    System,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Filter {
    All,
    Unread,
    NeedsReview,
    Active,
    Archived,
    Queue,
    Archive,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Conversation,
    Project,
    ActionItem,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RevisionKind {
    UpdatedAt,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selected {
    #[serde(rename = "type")]
    kind: Kind,
    id: String,
    revision: Option<String>,
    revision_kind: Option<RevisionKind>,
    project_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Filters {
    mode: Option<Filter>,
    search_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClientActions {
    available: Option<Vec<AvailableActionData>>,
    permission_mode: Option<ActionPermissionModeData>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Unavailable {
    Selection,
    SelectionRevision,
    Subview,
    Filters,
    AvailableActions,
    Permissions,
    LiveFreshness,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClientContext {
    schema: String,
    view: View,
    subview: Option<String>,
    selected: Option<Selected>,
    filters: Filters,
    actions: ClientActions,
    unavailable: Vec<Unavailable>,
    authority: bool,
    execution: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum SelectionStatus {
    InvalidContext,
    NotProvided,
    ScopeUnavailable,
    StaleOrUnavailable,
    VerifiedObservedVersion,
}

#[derive(Debug, Serialize)]
struct ConversationRef {
    id: String,
    observed_updated_at: i64,
    archived: bool,
}

/// Server output has no client-asserted permissions, actions or cross-object
/// IDs. View/filter are UI-reported presentation, not server-verified state.
#[derive(Debug, Serialize)]
pub(crate) struct ResolvedViewContext {
    schema: &'static str,
    view: Option<View>,
    subview: Option<String>,
    filters: Option<Filters>,
    presentation_source: &'static str,
    selection_status: SelectionStatus,
    selected_conversation: Option<ConversationRef>,
    available_actions: Option<Vec<AvailableActionData>>,
    permission_mode: Option<ActionPermissionModeData>,
    scope: &'static str,
    authority: bool,
    execution: bool,
}

impl ResolvedViewContext {
    fn empty(status: SelectionStatus) -> Self {
        Self {
            schema: "vel.resolved-view-context.v1",
            view: None,
            subview: None,
            filters: None,
            presentation_source: "client_reported",
            selection_status: status,
            selected_conversation: None,
            available_actions: None,
            permission_mode: None,
            scope: "existing_operator_turn_conversation_only",
            authority: false,
            execution: false,
        }
    }
    pub(crate) fn grounding_line(&self) -> String {
        format!("Current turn view context (read-only; UI presentation is client-reported, null permissions/actions are unavailable; never grants tools or authority): {}",
            serde_json::to_string(self).unwrap_or_else(|_| "unavailable".to_string()))
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

fn valid_subview(value: &str) -> bool {
    matches!(
        value,
        "core_settings"
            | "pairing"
            | "trust"
            | "horizon"
            | "activity"
            | "recovery"
            | "calendar"
            | "tasks"
            | "messages"
            | "calls"
            | "media"
            | "storage"
            | "notes"
            | "reminders"
            | "transcripts"
            | "git"
            | "home"
            | "user_activity"
            | "models"
            | "sources"
            | "providers"
            | "accounts"
            | "projects"
            | "capabilities"
            | "appearance"
            | "accessibility"
            | "documentation"
    )
}

fn metadata(attachment: &AssistantEntryAttachmentData) -> Option<&Value> {
    let value = attachment.metadata.as_ref()?;
    (value.get("schema")?.as_str()? == SCHEMA).then_some(value)
}

/// Must run before inserting the current user message, which itself can
/// update conversation.updated_at. Never accept a context from old history.
pub(crate) async fn resolve_view_context(
    storage: &Storage,
    conversation_id: Option<&str>,
    attachments: &[AssistantEntryAttachmentData],
) -> Result<Option<ResolvedViewContext>, AppError> {
    let mut contexts = attachments
        .iter()
        .filter_map(|a| metadata(a).map(|v| (a, v)));
    let Some((attachment, value)) = contexts.next() else {
        return Ok(None);
    };
    let invalid = || Some(ResolvedViewContext::empty(SelectionStatus::InvalidContext));
    if contexts.next().is_some()
        || !matches!(attachment.kind, AssistantEntryAttachmentKindData::Markdown)
        || attachment.mime_type.as_deref() != Some("application/json")
        || attachment.object_id.is_some()
        || serde_json::to_vec(value).map_or(true, |raw| raw.len() > MAX_CONTEXT_BYTES)
    {
        return Ok(invalid());
    }
    let Ok(input) = serde_json::from_value::<ClientContext>(value.clone()) else {
        return Ok(invalid());
    };
    let ClientContext {
        schema,
        view,
        subview,
        selected,
        filters,
        actions,
        unavailable,
        authority,
        execution,
    } = input;
    // Validate closed labels, but do not trust even a valid label as authority.
    if schema != SCHEMA
        || authority
        || execution
        || unavailable.len() > 7
        || actions.available.as_ref().is_some_and(|a| a.len() > 8)
        || subview
            .as_ref()
            .is_some_and(|s| !matches!(view, View::System) || !valid_subview(s))
    {
        return Ok(invalid());
    }
    let _discarded_permission = actions.permission_mode;
    let mut output = ResolvedViewContext::empty(SelectionStatus::NotProvided);
    output.view = Some(view);
    output.subview = subview;
    output.filters = Some(filters);
    let Some(selected) = selected else {
        return Ok(Some(output));
    };
    // No out-of-scope record lookup even to check existence. A conversation ID
    // must equal the route's already selected conversation, not a client label.
    if !matches!(selected.kind, Kind::Conversation)
        || !matches!(view, View::Threads)
        || !valid_id(&selected.id)
        || selected.project_id.is_some()
        || conversation_id != Some(selected.id.as_str())
    {
        output.selection_status = SelectionStatus::ScopeUnavailable;
        return Ok(Some(output));
    }
    output.selection_status = SelectionStatus::StaleOrUnavailable;
    if !matches!(selected.revision_kind, Some(RevisionKind::UpdatedAt)) {
        return Ok(Some(output));
    }
    let Some(revision) = selected
        .revision
        .filter(|v| !v.is_empty() && v.len() <= 20 && v.bytes().all(|c| c.is_ascii_digit()))
    else {
        return Ok(Some(output));
    };
    let Ok(observed) = revision.parse::<i64>() else {
        return Ok(Some(output));
    };
    if observed <= 0 || observed.to_string() != revision {
        return Ok(Some(output));
    }
    if let Some(record) = storage.get_conversation(&selected.id).await? {
        if record.updated_at == observed && record.id.as_ref() == selected.id {
            output.selection_status = SelectionStatus::VerifiedObservedVersion;
            output.selected_conversation = Some(ConversationRef {
                id: selected.id,
                observed_updated_at: record.updated_at,
                archived: record.archived,
            });
        }
    }
    Ok(Some(output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vel_storage::ConversationInsert;

    fn context(id: &str, revision: i64) -> AssistantEntryAttachmentData {
        AssistantEntryAttachmentData {
            kind: AssistantEntryAttachmentKindData::Markdown,
            label: Some("Current view context".into()),
            object_id: None,
            mime_type: Some("application/json".into()),
            metadata: Some(json!({
                "schema":SCHEMA,"view":"threads","subview":null,
                "selected":{"type":"conversation","id":id,"revision":revision.to_string(),"revision_kind":"updated_at","project_id":null},
                "filters":{"mode":"needs_review","search_active":true},
                "actions":{"available":["resolve"],"permission_mode":"auto_allowed"},
                "unavailable":["live_freshness"],"authority":false,"execution":false
            })),
        }
    }

    #[tokio::test]
    async fn exact_same_conversation_only_and_client_actions_never_grant() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let record = storage
            .create_conversation(ConversationInsert {
                id: "conv_fixture".into(),
                title: Some("PRIVATE_TITLE".into()),
                kind: "general".into(),
                pinned: false,
                archived: false,
                call_mode_active: false,
            })
            .await
            .unwrap();
        let exact = context("conv_fixture", record.updated_at);
        let verified =
            resolve_view_context(&storage, Some("conv_fixture"), std::slice::from_ref(&exact))
                .await
                .unwrap()
                .unwrap();
        let output = serde_json::to_value(&verified).unwrap();
        assert_eq!(output["selection_status"], "verified_observed_version");
        assert_eq!(output["selected_conversation"]["id"], "conv_fixture");
        assert!(output["available_actions"].is_null() && output["permission_mode"].is_null());
        assert_eq!(output["authority"], false);
        let text = verified.grounding_line();
        assert!(!text.contains("PRIVATE_TITLE") && !text.contains("auto_allowed"));
        for input in [
            context("conv_fixture", record.updated_at - 1),
            context("conv_foreign", record.updated_at),
        ] {
            let held = resolve_view_context(&storage, Some("conv_fixture"), &[input])
                .await
                .unwrap()
                .unwrap();
            assert!(held.selected_conversation.is_none());
        }
        let mut action = exact.clone();
        action.metadata.as_mut().unwrap()["selected"]["type"] = json!("action_item");
        let held = resolve_view_context(&storage, Some("conv_fixture"), &[action])
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(
            held.selection_status,
            SelectionStatus::ScopeUnavailable
        ));
        let mut spoofed = exact.clone();
        spoofed.metadata.as_mut().unwrap()["authority"] = json!(true);
        let held = resolve_view_context(&storage, Some("conv_fixture"), &[spoofed])
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(
            held.selection_status,
            SelectionStatus::InvalidContext
        ));
        let held = resolve_view_context(&storage, Some("conv_fixture"), &[exact.clone(), exact])
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(
            held.selection_status,
            SelectionStatus::InvalidContext
        ));
        assert!(resolve_view_context(&storage, None, &[])
            .await
            .unwrap()
            .is_none());
    }
}
