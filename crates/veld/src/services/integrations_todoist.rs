use std::collections::{HashMap, HashSet};

use reqwest::{Method, StatusCode, Url};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use time::{format_description::well_known::Rfc3339, Date, Month, OffsetDateTime, Time};
use vel_core::{
    Commitment, CommitmentStatus, ConflictCaseKind, IntegrationConnectionId,
    IntegrationConnectionStatus, IntegrationFamily, IntegrationProvider, IntegrationSourceRef,
    NodeIdentity, OrderingStamp, ProjectId, WritebackTargetRef,
};
use vel_storage::{
    CommitmentInsert, IntegrationConnectionFilters, IntegrationConnectionInsert, SignalInsert,
    Storage, UpstreamObjectRefRecord,
};

use crate::errors::AppError;

pub(crate) const TODOIST_SETTINGS_KEY: &str = "integration_todoist";
pub(crate) const TODOIST_SECRETS_KEY: &str = "integration_todoist_secrets";

const TODOIST_PROVIDER_KEY: &str = "todoist";
const TODOIST_SYNC_API_BASE_URL: &str = "https://api.todoist.com/api/v1";
const TODOIST_REST_API_BASE_URL: &str = "https://api.todoist.com/rest/v2";
const DEFAULT_ORDERING_NODE_ID: &str = "00000000-0000-0000-0000-000000000000";
const WAITING_ON_LABEL_PREFIX: &str = "waiting_on:";
const REVIEW_STATE_LABEL_PREFIX: &str = "review_state:";
const SCHEDULED_FOR_LABEL_PREFIX: &str = "scheduled_for:";
const PRIORITY_LABEL_PREFIX: &str = "priority:";

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct TodoistCompletedTaskSnapshot {
    pub id: String,
    pub content: String,
    pub labels: Vec<String>,
    #[allow(dead_code)] // Retained from upstream payload for future project-aware reconciliation.
    pub project_id: Option<String>,
    pub due: Option<TodoistDue>,
    pub deadline: Option<TodoistDue>,
    pub updated_at: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct IntegrationGuidance {
    pub title: String,
    pub detail: String,
    pub action: String,
}

#[derive(Debug, Clone)]
pub(crate) struct TodoistStatus {
    pub configured: bool,
    pub connected: bool,
    pub has_api_token: bool,
    pub last_sync_at: Option<i64>,
    pub last_sync_status: Option<String>,
    pub last_error: Option<String>,
    pub last_item_count: Option<u32>,
    pub guidance: Option<IntegrationGuidance>,
    pub write_capabilities: TodoistWriteCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct TodoistSettings {
    pub api_token: Option<String>,
    pub last_sync_at: Option<i64>,
    pub last_sync_status: Option<String>,
    pub last_error: Option<String>,
    pub last_item_count: Option<u32>,
    pub inbox_project_id: Option<String>,
    #[serde(default)]
    pub write_capabilities: TodoistWriteCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct TodoistPublicSettings {
    pub last_sync_at: Option<i64>,
    pub last_sync_status: Option<String>,
    pub last_error: Option<String>,
    pub last_item_count: Option<u32>,
    pub inbox_project_id: Option<String>,
    #[serde(default)]
    pub write_capabilities: TodoistWriteCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct TodoistSecrets {
    pub api_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoistWriteCapabilities {
    #[serde(default = "default_true")]
    pub completion_status: bool,
    #[serde(default = "default_true")]
    pub due_date: bool,
    #[serde(default)]
    pub tags: bool,
}

impl Default for TodoistWriteCapabilities {
    fn default() -> Self {
        Self {
            completion_status: true,
            due_date: true,
            tags: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TodoistWriteCapabilitiesPatch {
    pub completion_status: Option<bool>,
    pub due_date: Option<bool>,
    pub tags: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct TodoistTaskMutation {
    pub content: Option<String>,
    pub project_id: Option<String>,
    pub scheduled_for: Option<String>,
    pub priority: Option<u8>,
    pub waiting_on: Option<String>,
    pub review_state: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub(crate) struct TodoistWritePlan {
    pub target: WritebackTargetRef,
    pub requested_payload: JsonValue,
    pub provenance: Vec<IntegrationSourceRef>,
    pub requested_by_node_id: String,
    execution: TodoistWriteExecutionPlan,
}

#[derive(Debug, Clone)]
enum TodoistWriteExecutionPlan {
    Create {
        connection_id: IntegrationConnectionId,
        mutation: TodoistTaskMutation,
        project: Option<ResolvedTodoistProject>,
    },
    Update {
        connection_id: IntegrationConnectionId,
        commitment: Commitment,
        upstream_ref: UpstreamObjectRefRecord,
        mutation: TodoistTaskMutation,
    },
    Complete {
        connection_id: IntegrationConnectionId,
        commitment: Commitment,
        upstream_ref: UpstreamObjectRefRecord,
    },
    Reopen {
        connection_id: IntegrationConnectionId,
        commitment: Commitment,
        upstream_ref: UpstreamObjectRefRecord,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum TodoistWriteExecutionResult {
    Applied {
        result_payload: JsonValue,
        target_external_id: Option<String>,
        provenance: Vec<IntegrationSourceRef>,
    },
    Conflict {
        kind: ConflictCaseKind,
        summary: String,
        upstream_payload: Option<JsonValue>,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct TodoistTaskFields {
    project_id: Option<ProjectId>,
    scheduled_for: Option<String>,
    priority: Option<u8>,
    waiting_on: Option<String>,
    review_state: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct TodoistLabelState {
    scheduled_for: Option<String>,
    priority: Option<u8>,
    waiting_on: Option<String>,
    review_state: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct ResolvedTodoistProject {
    project_id: Option<ProjectId>,
    project_slug: Option<String>,
    display_name: Option<String>,
    upstream_id: Option<String>,
}

#[derive(Debug, Clone)]
struct PersistedTodoistTask {
    commitment_id: String,
    source_ref: IntegrationSourceRef,
}

pub(crate) fn todoist_status(settings: &TodoistSettings) -> TodoistStatus {
    TodoistStatus {
        configured: settings.api_token.is_some(),
        connected: settings.api_token.is_some(),
        has_api_token: settings.api_token.is_some(),
        last_sync_at: settings.last_sync_at,
        last_sync_status: settings.last_sync_status.clone(),
        last_error: settings.last_error.clone(),
        last_item_count: settings.last_item_count,
        guidance: todoist_guidance(settings),
        write_capabilities: settings.write_capabilities.clone(),
    }
}

pub(crate) async fn update_todoist_settings(
    storage: &Storage,
    api_token: Option<String>,
    write_capabilities: Option<TodoistWriteCapabilitiesPatch>,
) -> Result<(), AppError> {
    let mut settings = load_todoist_settings(storage).await?;
    if let Some(value) = api_token {
        settings.api_token = normalize_optional(value);
    }
    if let Some(patch) = write_capabilities {
        if let Some(value) = patch.completion_status {
            settings.write_capabilities.completion_status = value;
        }
        if let Some(value) = patch.due_date {
            settings.write_capabilities.due_date = value;
        }
        if let Some(value) = patch.tags {
            settings.write_capabilities.tags = value;
        }
    }
    save_todoist_settings(storage, &settings).await
}

pub(crate) async fn disconnect_todoist(storage: &Storage) -> Result<(), AppError> {
    let mut settings = load_todoist_settings(storage).await?;
    settings.api_token = None;
    settings.last_sync_status = Some("disconnected".to_string());
    settings.last_error = None;
    settings.inbox_project_id = None;
    save_todoist_settings(storage, &settings).await
}

pub(crate) async fn sync_todoist(storage: &Storage) -> Result<Option<u32>, AppError> {
    let mut settings = load_todoist_settings(storage).await?;
    let Some(api_token) = settings.api_token.clone() else {
        return Ok(None);
    };

    let client = reqwest::Client::new();
    let tasks = todoist_sync_request_list::<TodoistTask>(&client, &api_token, "/tasks").await?;
    let projects =
        todoist_sync_request_list::<TodoistProject>(&client, &api_token, "/projects").await?;
    settings.inbox_project_id = projects
        .iter()
        .find(|project| project.is_inbox_project)
        .map(|project| project.id.clone());
    let project_names = projects
        .into_iter()
        .map(|project| (project.id, project.name))
        .collect::<HashMap<_, _>>();
    let connection_id = ensure_todoist_connection(storage).await?;
    let existing_commitments = storage.list_commitments(None, None, None, 2000).await?;
    let active_todoist_ids = tasks
        .iter()
        .map(|task| task.id.clone())
        .collect::<HashSet<_>>();
    let mut signals_count = 0u32;

    for item in tasks
        .into_iter()
        .filter(|task| !task.content.trim().is_empty())
    {
        let source_id = format!("todoist_{}", item.id);
        let existing =
            find_existing_todoist_commitment(&existing_commitments, &source_id, &item.id);
        let persisted = persist_todoist_task(
            storage,
            existing,
            &item,
            &connection_id,
            project_names
                .get(item.project_id.as_deref().unwrap_or(""))
                .map(String::as_str),
            settings.inbox_project_id.as_deref(),
            DEFAULT_ORDERING_NODE_ID,
            true,
        )
        .await?;
        if !persisted.commitment_id.is_empty() {
            cancel_duplicate_todoist_commitments(
                storage,
                &existing_commitments,
                &persisted.commitment_id,
                &source_id,
                &item.id,
            )
            .await?;
            signals_count += 1;
        }
    }
    cancel_missing_todoist_commitments(storage, &existing_commitments, &active_todoist_ids).await?;

    settings.last_sync_at = Some(now_ts());
    settings.last_sync_status = Some("ok".to_string());
    settings.last_error = None;
    settings.last_item_count = Some(signals_count);
    save_todoist_settings(storage, &settings).await?;
    Ok(Some(signals_count))
}

fn find_existing_todoist_commitment<'a>(
    commitments: &'a [Commitment],
    source_id: &str,
    todoist_id: &str,
) -> Option<&'a Commitment> {
    commitments
        .iter()
        .find(|commitment| {
            commitment.source_type == TODOIST_PROVIDER_KEY
                && commitment.source_id.as_deref() == Some(source_id)
        })
        .or_else(|| {
            commitments.iter().find(|commitment| {
                commitment.source_type == TODOIST_PROVIDER_KEY
                    && todoist_id_from_metadata(&commitment.metadata_json).as_deref()
                        == Some(todoist_id)
            })
        })
}

fn todoist_id_from_metadata(metadata_json: &JsonValue) -> Option<String> {
    metadata_json
        .get("todoist_id")
        .and_then(|value| match value {
            JsonValue::String(value) => Some(value.clone()),
            JsonValue::Number(value) => Some(value.to_string()),
            _ => None,
        })
}

async fn cancel_duplicate_todoist_commitments(
    storage: &Storage,
    commitments: &[Commitment],
    canonical_commitment_id: &str,
    source_id: &str,
    todoist_id: &str,
) -> Result<(), AppError> {
    for commitment in commitments {
        if commitment.id.as_ref() == canonical_commitment_id
            || commitment.source_type != TODOIST_PROVIDER_KEY
            || !todoist_commitment_matches_remote(commitment, source_id, todoist_id)
        {
            continue;
        }

        let mut metadata = commitment.metadata_json.clone();
        if let Some(object) = metadata.as_object_mut() {
            object.insert(
                "duplicate_of_commitment_id".to_string(),
                JsonValue::String(canonical_commitment_id.to_string()),
            );
            object.insert(
                "duplicate_resolution".to_string(),
                JsonValue::String("todoist_sync_reconciled".to_string()),
            );
        }

        storage
            .update_commitment(
                commitment.id.as_ref(),
                None,
                Some(CommitmentStatus::Cancelled),
                Some(None),
                None,
                None,
                Some(&metadata),
            )
            .await?;
    }

    Ok(())
}

async fn cancel_missing_todoist_commitments(
    storage: &Storage,
    commitments: &[Commitment],
    active_todoist_ids: &HashSet<String>,
) -> Result<(), AppError> {
    for commitment in commitments {
        if commitment.source_type != TODOIST_PROVIDER_KEY
            || commitment.status != CommitmentStatus::Open
        {
            continue;
        }

        let Some(todoist_id) = todoist_commitment_remote_id(commitment) else {
            continue;
        };
        if active_todoist_ids.contains(&todoist_id) {
            continue;
        }

        let mut metadata = commitment.metadata_json.clone();
        if let Some(object) = metadata.as_object_mut() {
            object.insert(
                "missing_resolution".to_string(),
                JsonValue::String("todoist_sync_missing_from_active_tasks".to_string()),
            );
            object.insert("missing_resolved_at".to_string(), JsonValue::from(now_ts()));
        }

        storage
            .update_commitment(
                commitment.id.as_ref(),
                None,
                Some(CommitmentStatus::Cancelled),
                Some(None),
                None,
                None,
                Some(&metadata),
            )
            .await?;
    }

    Ok(())
}

fn todoist_commitment_matches_remote(
    commitment: &Commitment,
    source_id: &str,
    todoist_id: &str,
) -> bool {
    commitment.source_id.as_deref() == Some(source_id)
        || todoist_id_from_metadata(&commitment.metadata_json).as_deref() == Some(todoist_id)
}

fn todoist_commitment_remote_id(commitment: &Commitment) -> Option<String> {
    todoist_id_from_metadata(&commitment.metadata_json).or_else(|| {
        commitment
            .source_id
            .as_deref()
            .and_then(|source_id| source_id.strip_prefix("todoist_"))
            .map(ToOwned::to_owned)
    })
}

pub(crate) async fn list_completed_todoist_tasks_for_window(
    storage: &Storage,
    start_ts: i64,
    end_ts: i64,
) -> Result<Vec<TodoistCompletedTaskSnapshot>, AppError> {
    let settings = load_todoist_settings(storage).await?;
    let Some(api_token) = settings.api_token else {
        return Ok(Vec::new());
    };

    let client = reqwest::Client::new();
    let since = OffsetDateTime::from_unix_timestamp(start_ts)
        .map_err(|error| AppError::internal(format!("todoist completed window start: {error}")))?
        .format(&Rfc3339)
        .map_err(|error| AppError::internal(format!("todoist completed window start: {error}")))?;
    let until = OffsetDateTime::from_unix_timestamp(end_ts)
        .map_err(|error| AppError::internal(format!("todoist completed window end: {error}")))?
        .format(&Rfc3339)
        .map_err(|error| AppError::internal(format!("todoist completed window end: {error}")))?;

    todoist_completed_request_list(&client, &api_token, &since, &until).await
}

pub(crate) async fn record_sync_error(storage: &Storage, error: &str) -> Result<(), AppError> {
    let mut settings = load_todoist_settings(storage).await?;
    settings.last_sync_at = Some(now_ts());
    settings.last_sync_status = Some("error".to_string());
    settings.last_error = Some(error.to_string());
    save_todoist_settings(storage, &settings).await
}

pub(crate) async fn load_todoist_settings(storage: &Storage) -> Result<TodoistSettings, AppError> {
    let public_settings: TodoistPublicSettings =
        load_settings(storage, TODOIST_SETTINGS_KEY).await?;
    let secrets: TodoistSecrets = load_secret_settings(storage, TODOIST_SECRETS_KEY).await?;
    Ok(TodoistSettings {
        api_token: secrets.api_token,
        last_sync_at: public_settings.last_sync_at,
        last_sync_status: public_settings.last_sync_status,
        last_error: public_settings.last_error,
        last_item_count: public_settings.last_item_count,
        inbox_project_id: public_settings.inbox_project_id,
        write_capabilities: public_settings.write_capabilities,
    })
}

pub(crate) async fn plan_todoist_create_task(
    storage: &Storage,
    requested_by_node_id: &str,
    mutation: TodoistTaskMutation,
) -> Result<TodoistWritePlan, AppError> {
    let settings = load_todoist_settings(storage).await?;
    if mutation.scheduled_for.is_some() {
        ensure_write_capability(&settings, TodoistWriteCapability::DueDate)?;
    }
    if mutation.tags.is_some() {
        ensure_write_capability(&settings, TodoistWriteCapability::Tags)?;
    }
    let connection_id = ensure_todoist_connection(storage).await?;
    let project = resolve_local_project(storage, mutation.project_id.as_deref()).await?;
    let has_project = project.project_id.is_some();
    let target = WritebackTargetRef {
        family: IntegrationFamily::Tasks,
        provider_key: TODOIST_PROVIDER_KEY.to_string(),
        project_id: project.project_id.clone(),
        connection_id: Some(connection_id.clone()),
        external_id: None,
    };
    Ok(TodoistWritePlan {
        requested_payload: todoist_requested_payload(&mutation, None),
        provenance: vec![],
        requested_by_node_id: normalize_requested_by_node_id(requested_by_node_id),
        target,
        execution: TodoistWriteExecutionPlan::Create {
            connection_id,
            mutation,
            project: has_project.then_some(project),
        },
    })
}

pub(crate) async fn plan_todoist_update_task(
    storage: &Storage,
    requested_by_node_id: &str,
    commitment_id: &str,
    mutation: TodoistTaskMutation,
) -> Result<TodoistWritePlan, AppError> {
    if mutation.content.is_none()
        && mutation.project_id.is_none()
        && mutation.scheduled_for.is_none()
        && mutation.priority.is_none()
        && mutation.waiting_on.is_none()
        && mutation.review_state.is_none()
        && mutation.tags.is_none()
    {
        return Err(AppError::bad_request(
            "todoist_update_task requires at least one changed field",
        ));
    }
    let settings = load_todoist_settings(storage).await?;
    if mutation.scheduled_for.is_some() {
        ensure_write_capability(&settings, TodoistWriteCapability::DueDate)?;
    }
    if mutation.tags.is_some() {
        ensure_write_capability(&settings, TodoistWriteCapability::Tags)?;
    }
    let connection_id = ensure_todoist_connection(storage).await?;
    let commitment = storage
        .get_commitment_by_id(commitment_id.trim())
        .await?
        .ok_or_else(|| AppError::not_found("todoist commitment not found"))?;
    let upstream_ref = storage
        .get_upstream_object_ref("commitment", commitment.id.as_ref())
        .await?
        .ok_or_else(|| AppError::bad_request("todoist commitment has no upstream source ref"))?;
    let target = upstream_ref_target(&upstream_ref, Some(connection_id.clone()));
    let provenance = vec![todoist_source_ref(
        &connection_id,
        &upstream_ref.external_id,
    )];
    Ok(TodoistWritePlan {
        requested_payload: todoist_requested_payload(&mutation, Some(commitment.id.as_ref())),
        provenance,
        requested_by_node_id: normalize_requested_by_node_id(requested_by_node_id),
        target,
        execution: TodoistWriteExecutionPlan::Update {
            connection_id,
            commitment,
            upstream_ref,
            mutation,
        },
    })
}

pub(crate) async fn plan_todoist_complete_task(
    storage: &Storage,
    requested_by_node_id: &str,
    commitment_id: &str,
) -> Result<TodoistWritePlan, AppError> {
    plan_existing_todoist_task(
        storage,
        requested_by_node_id,
        commitment_id,
        TodoistExistingAction::Complete,
    )
    .await
}

pub(crate) async fn plan_todoist_reopen_task(
    storage: &Storage,
    requested_by_node_id: &str,
    commitment_id: &str,
) -> Result<TodoistWritePlan, AppError> {
    plan_existing_todoist_task(
        storage,
        requested_by_node_id,
        commitment_id,
        TodoistExistingAction::Reopen,
    )
    .await
}

pub(crate) async fn execute_todoist_write_plan(
    storage: &Storage,
    plan: &TodoistWritePlan,
) -> Result<TodoistWriteExecutionResult, AppError> {
    let settings = load_todoist_settings(storage).await?;
    let api_token = settings
        .api_token
        .ok_or_else(|| AppError::bad_request("todoist api token is required"))?;
    let client = reqwest::Client::new();
    execute_todoist_write_plan_with_base_url(
        storage,
        &client,
        &api_token,
        TODOIST_REST_API_BASE_URL,
        plan,
    )
    .await
}

async fn execute_todoist_write_plan_with_base_url(
    storage: &Storage,
    client: &reqwest::Client,
    api_token: &str,
    base_url: &str,
    plan: &TodoistWritePlan,
) -> Result<TodoistWriteExecutionResult, AppError> {
    match &plan.execution {
        TodoistWriteExecutionPlan::Create {
            connection_id,
            mutation,
            project,
        } => {
            let payload = todoist_upstream_payload(mutation, project.as_ref(), None)?;
            let created: TodoistTask = todoist_rest_request(
                client,
                api_token,
                base_url,
                Method::POST,
                "/tasks",
                Some(payload),
            )
            .await?;
            let persisted = persist_todoist_task(
                storage,
                None,
                &created,
                connection_id,
                project
                    .as_ref()
                    .and_then(|value| value.display_name.as_deref()),
                None,
                &plan.requested_by_node_id,
                true,
            )
            .await?;
            let source_ref = persisted.source_ref;
            Ok(TodoistWriteExecutionResult::Applied {
                result_payload: json!({
                    "task": todoist_task_payload(&created),
                    "commitment_id": persisted.commitment_id,
                    "operation": "todoist_create_task",
                }),
                target_external_id: Some(created.id.clone()),
                provenance: vec![source_ref],
            })
        }
        TodoistWriteExecutionPlan::Update {
            connection_id,
            commitment,
            upstream_ref,
            mutation,
        } => {
            let current =
                todoist_get_task(client, api_token, base_url, &upstream_ref.external_id).await?;
            if let Some(conflict) = detect_upstream_conflict(upstream_ref, &current) {
                return Ok(TodoistWriteExecutionResult::Conflict {
                    kind: conflict,
                    summary: format!(
                        "todoist_update_task blocked because upstream task {} changed since the last synced snapshot",
                        upstream_ref.external_id
                    ),
                    upstream_payload: Some(todoist_task_payload(&current)),
                });
            }
            let resolved_project = match mutation.project_id.as_deref() {
                Some(local_project_id) => {
                    Some(resolve_local_project(storage, Some(local_project_id)).await?)
                }
                None => None,
            };
            let payload =
                todoist_upstream_payload(mutation, resolved_project.as_ref(), Some(&current))?;
            let endpoint = format!("/tasks/{}", upstream_ref.external_id);
            let updated: TodoistTask = todoist_rest_request(
                client,
                api_token,
                base_url,
                Method::POST,
                &endpoint,
                Some(payload),
            )
            .await?;
            let persisted = persist_todoist_task(
                storage,
                Some(commitment),
                &updated,
                connection_id,
                resolved_project
                    .as_ref()
                    .and_then(|value| value.display_name.as_deref()),
                None,
                &plan.requested_by_node_id,
                true,
            )
            .await?;
            Ok(TodoistWriteExecutionResult::Applied {
                result_payload: json!({
                    "task": todoist_task_payload(&updated),
                    "commitment_id": persisted.commitment_id,
                    "operation": "todoist_update_task",
                }),
                target_external_id: Some(updated.id.clone()),
                provenance: vec![persisted.source_ref],
            })
        }
        TodoistWriteExecutionPlan::Complete {
            connection_id,
            commitment,
            upstream_ref,
        } => {
            let current =
                todoist_get_task(client, api_token, base_url, &upstream_ref.external_id).await?;
            if let Some(conflict) = detect_upstream_conflict(upstream_ref, &current) {
                return Ok(TodoistWriteExecutionResult::Conflict {
                    kind: conflict,
                    summary: format!(
                        "todoist_complete_task blocked because upstream task {} changed since the last synced snapshot",
                        upstream_ref.external_id
                    ),
                    upstream_payload: Some(todoist_task_payload(&current)),
                });
            }
            let endpoint = format!("/tasks/{}/close", upstream_ref.external_id);
            let _: JsonValue =
                todoist_rest_request(client, api_token, base_url, Method::POST, &endpoint, None)
                    .await?;
            let refreshed = completed_task_after_close(
                &current,
                todoist_try_get_task(client, api_token, base_url, &upstream_ref.external_id)
                    .await?,
                OffsetDateTime::now_utc(),
            );
            let persisted = persist_todoist_task(
                storage,
                Some(commitment),
                &refreshed,
                connection_id,
                None,
                None,
                &plan.requested_by_node_id,
                true,
            )
            .await?;
            Ok(TodoistWriteExecutionResult::Applied {
                result_payload: json!({
                    "task": todoist_task_payload(&refreshed),
                    "commitment_id": persisted.commitment_id,
                    "operation": "todoist_complete_task",
                }),
                target_external_id: Some(refreshed.id.clone()),
                provenance: vec![persisted.source_ref],
            })
        }
        TodoistWriteExecutionPlan::Reopen {
            connection_id,
            commitment,
            upstream_ref,
        } => {
            let current =
                todoist_get_task(client, api_token, base_url, &upstream_ref.external_id).await?;
            if let Some(conflict) = detect_upstream_conflict(upstream_ref, &current) {
                return Ok(TodoistWriteExecutionResult::Conflict {
                    kind: conflict,
                    summary: format!(
                        "todoist_reopen_task blocked because upstream task {} changed since the last synced snapshot",
                        upstream_ref.external_id
                    ),
                    upstream_payload: Some(todoist_task_payload(&current)),
                });
            }
            let endpoint = format!("/tasks/{}/reopen", upstream_ref.external_id);
            let _: JsonValue =
                todoist_rest_request(client, api_token, base_url, Method::POST, &endpoint, None)
                    .await?;
            let refreshed =
                todoist_get_task(client, api_token, base_url, &upstream_ref.external_id).await?;
            let persisted = persist_todoist_task(
                storage,
                Some(commitment),
                &refreshed,
                connection_id,
                None,
                None,
                &plan.requested_by_node_id,
                true,
            )
            .await?;
            Ok(TodoistWriteExecutionResult::Applied {
                result_payload: json!({
                    "task": todoist_task_payload(&refreshed),
                    "commitment_id": persisted.commitment_id,
                    "operation": "todoist_reopen_task",
                }),
                target_external_id: Some(refreshed.id.clone()),
                provenance: vec![persisted.source_ref],
            })
        }
    }
}

async fn load_settings<T>(storage: &Storage, key: &str) -> Result<T, AppError>
where
    T: for<'de> Deserialize<'de> + Default,
{
    let all = storage.get_all_settings().await?;
    Ok(all
        .get(key)
        .cloned()
        .map(|value| {
            serde_json::from_value::<T>(value).unwrap_or_else(|err| {
                tracing::warn!(
                    key = %key,
                    error = %err,
                    "integration settings deserialization failed, using defaults"
                );
                T::default()
            })
        })
        .unwrap_or_default())
}

async fn save_todoist_settings(
    storage: &Storage,
    settings: &TodoistSettings,
) -> Result<(), AppError> {
    let public_settings = TodoistPublicSettings {
        last_sync_at: settings.last_sync_at,
        last_sync_status: settings.last_sync_status.clone(),
        last_error: settings.last_error.clone(),
        last_item_count: settings.last_item_count,
        inbox_project_id: settings.inbox_project_id.clone(),
        write_capabilities: settings.write_capabilities.clone(),
    };
    let secrets = TodoistSecrets {
        api_token: settings.api_token.clone(),
    };
    save_settings(storage, TODOIST_SETTINGS_KEY, &public_settings).await?;
    save_secret_settings(storage, TODOIST_SECRETS_KEY, &secrets).await
}

async fn save_settings<T>(storage: &Storage, key: &str, value: &T) -> Result<(), AppError>
where
    T: Serialize,
{
    let value = serde_json::to_value(value).map_err(|error| {
        AppError::internal(format!("serialize integration settings: {}", error))
    })?;
    storage.set_setting(key, &value).await?;
    Ok(())
}

async fn load_secret_settings<T>(storage: &Storage, key: &str) -> Result<T, AppError>
where
    T: for<'de> Deserialize<'de> + Default,
{
    Ok(storage
        .get_secret_setting(key)
        .await?
        .map(|value| {
            serde_json::from_value::<T>(value).unwrap_or_else(|err| {
                tracing::warn!(
                    key = %key,
                    error = %err,
                    "integration secret settings deserialization failed, using defaults"
                );
                T::default()
            })
        })
        .unwrap_or_default())
}

async fn save_secret_settings<T>(storage: &Storage, key: &str, value: &T) -> Result<(), AppError>
where
    T: Serialize,
{
    let value = serde_json::to_value(value).map_err(|error| {
        AppError::internal(format!("serialize integration secret settings: {}", error))
    })?;
    storage.set_secret_setting(key, &value).await?;
    Ok(())
}

fn todoist_guidance(settings: &TodoistSettings) -> Option<IntegrationGuidance> {
    if settings.api_token.is_none() {
        return Some(guidance(
            "Todoist token missing",
            "Save a Todoist API token before attempting sync.".to_string(),
            "Save token",
        ));
    }
    if settings.last_sync_status.as_deref() == Some("error") {
        return Some(guidance(
            "Todoist sync failed",
            settings
                .last_error
                .clone()
                .unwrap_or_else(|| "Todoist sync last failed.".to_string()),
            "Inspect history and retry sync",
        ));
    }
    if settings.last_sync_at.is_none() {
        return Some(guidance(
            "Todoist has not synced yet",
            "Run a Todoist sync to load open commitments and due tasks.".to_string(),
            "Sync now",
        ));
    }
    None
}

fn guidance(title: &str, detail: String, action: &str) -> IntegrationGuidance {
    IntegrationGuidance {
        title: title.to_string(),
        detail,
        action: action.to_string(),
    }
}

fn normalize_optional(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy)]
enum TodoistWriteCapability {
    CompletionStatus,
    DueDate,
    Tags,
}

fn ensure_write_capability(
    settings: &TodoistSettings,
    capability: TodoistWriteCapability,
) -> Result<(), AppError> {
    let (enabled, label) = match capability {
        TodoistWriteCapability::CompletionStatus => (
            settings.write_capabilities.completion_status,
            "completion status",
        ),
        TodoistWriteCapability::DueDate => (settings.write_capabilities.due_date, "due date"),
        TodoistWriteCapability::Tags => (settings.write_capabilities.tags, "tags"),
    };
    if enabled {
        Ok(())
    } else {
        Err(AppError::forbidden(format!(
            "todoist {label} writeback is disabled in system settings"
        )))
    }
}

fn normalize_requested_by_node_id(node_id: &str) -> String {
    let trimmed = node_id.trim();
    if trimmed.is_empty() {
        DEFAULT_ORDERING_NODE_ID.to_string()
    } else {
        trimmed.to_string()
    }
}

fn now_ts() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn parse_rfc3339(value: &str) -> Option<i64> {
    OffsetDateTime::parse(value, &Rfc3339)
        .ok()
        .map(|date_time| date_time.unix_timestamp())
}

fn parse_iso_datetime(value: &str) -> Option<i64> {
    let trimmed = value.trim();
    parse_rfc3339(trimmed)
        .or_else(|| {
            let normalized = if trimmed.ends_with('Z') {
                trimmed.to_string()
            } else {
                format!("{trimmed}Z")
            };
            parse_rfc3339(&normalized)
        })
        .or_else(|| {
            let normalized = if trimmed.len() == 10 {
                format!("{trimmed}T00:00:00Z")
            } else {
                return None;
            };
            parse_rfc3339(&normalized)
        })
}

async fn ensure_todoist_connection(storage: &Storage) -> Result<IntegrationConnectionId, AppError> {
    let mut existing = storage
        .list_integration_connections(IntegrationConnectionFilters {
            family: Some(IntegrationFamily::Tasks),
            provider_key: Some(TODOIST_PROVIDER_KEY.to_string()),
            status: None,
            include_disabled: true,
        })
        .await?;
    if let Some(connection) = existing.pop() {
        return Ok(connection.id);
    }

    let provider = IntegrationProvider::new(IntegrationFamily::Tasks, TODOIST_PROVIDER_KEY)
        .map_err(|error| AppError::internal(format!("todoist provider: {error}")))?;
    storage
        .insert_integration_connection(IntegrationConnectionInsert {
            family: IntegrationFamily::Tasks,
            provider,
            status: IntegrationConnectionStatus::Pending,
            display_name: "Todoist".to_string(),
            account_ref: None,
            metadata_json: json!({ "foundation": true }),
        })
        .await
        .map_err(Into::into)
}

async fn todoist_sync_request_list<T>(
    client: &reqwest::Client,
    api_token: &str,
    endpoint: &str,
) -> Result<Vec<T>, AppError>
where
    T: for<'de> Deserialize<'de>,
{
    let mut all_items = Vec::new();
    let mut cursor: Option<String> = None;

    loop {
        let value =
            todoist_sync_request_json(client, api_token, endpoint, cursor.as_deref()).await?;
        if let Ok(items) = serde_json::from_value::<Vec<T>>(value.clone()) {
            all_items.extend(items);
            break;
        }

        let page: TodoistPage<T> = serde_json::from_value(value)
            .map_err(|error| AppError::internal(format!("todoist decode results: {}", error)))?;
        all_items.extend(page.results);

        match page.next_cursor {
            Some(next_cursor) if !next_cursor.is_empty() => {
                cursor = Some(next_cursor);
            }
            _ => break,
        }
    }

    Ok(all_items)
}

async fn todoist_sync_request_json(
    client: &reqwest::Client,
    api_token: &str,
    endpoint: &str,
    cursor: Option<&str>,
) -> Result<JsonValue, AppError> {
    let mut url = Url::parse(&format!("{}{}", TODOIST_SYNC_API_BASE_URL, endpoint))
        .map_err(|error| AppError::internal(format!("todoist url: {}", error)))?;
    if let Some(cursor) = cursor {
        url.query_pairs_mut().append_pair("cursor", cursor);
    }

    client
        .get(url)
        .bearer_auth(api_token)
        .send()
        .await
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?
        .error_for_status()
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?
        .json()
        .await
        .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))
}

async fn todoist_completed_request_list(
    client: &reqwest::Client,
    api_token: &str,
    since: &str,
    until: &str,
) -> Result<Vec<TodoistCompletedTaskSnapshot>, AppError> {
    let mut all_items = Vec::new();
    let mut cursor: Option<String> = None;

    loop {
        let page =
            todoist_completed_request_page(client, api_token, since, until, cursor.as_deref())
                .await?;
        all_items.extend(page.items);
        match page.next_cursor {
            Some(next_cursor) if !next_cursor.is_empty() => {
                cursor = Some(next_cursor);
            }
            _ => break,
        }
    }

    Ok(all_items)
}

async fn todoist_completed_request_page(
    client: &reqwest::Client,
    api_token: &str,
    since: &str,
    until: &str,
    cursor: Option<&str>,
) -> Result<TodoistCompletedPage, AppError> {
    let mut url = Url::parse(&format!(
        "{}/tasks/completed/by_completion_date",
        TODOIST_SYNC_API_BASE_URL
    ))
    .map_err(|error| AppError::internal(format!("todoist url: {}", error)))?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("since", since);
        query.append_pair("until", until);
        if let Some(cursor) = cursor {
            query.append_pair("cursor", cursor);
        }
    }

    client
        .get(url)
        .bearer_auth(api_token)
        .send()
        .await
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?
        .error_for_status()
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?
        .json()
        .await
        .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))
}

async fn todoist_rest_request<T>(
    client: &reqwest::Client,
    api_token: &str,
    base_url: &str,
    method: Method,
    endpoint: &str,
    body: Option<JsonValue>,
) -> Result<T, AppError>
where
    T: DeserializeOwned,
{
    let url = Url::parse(&format!("{}{}", base_url.trim_end_matches('/'), endpoint))
        .map_err(|error| AppError::internal(format!("todoist url: {}", error)))?;
    let mut request = client.request(method, url).bearer_auth(api_token);
    if let Some(body) = body {
        request = request.json(&body);
    }

    let response = request
        .send()
        .await
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?
        .error_for_status()
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?;
    let bytes = response
        .bytes()
        .await
        .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))?;

    if bytes.is_empty() {
        serde_json::from_value(json!({}))
            .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))
    } else {
        serde_json::from_slice(&bytes)
            .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))
    }
}

async fn todoist_get_task(
    client: &reqwest::Client,
    api_token: &str,
    base_url: &str,
    task_id: &str,
) -> Result<TodoistTask, AppError> {
    let endpoint = format!("/tasks/{}", task_id.trim());
    todoist_rest_request(client, api_token, base_url, Method::GET, &endpoint, None).await
}

async fn todoist_try_get_task(
    client: &reqwest::Client,
    api_token: &str,
    base_url: &str,
    task_id: &str,
) -> Result<Option<TodoistTask>, AppError> {
    let endpoint = format!("/tasks/{}", task_id.trim());
    let url = Url::parse(&format!("{}{}", base_url.trim_end_matches('/'), endpoint))
        .map_err(|error| AppError::internal(format!("todoist url: {}", error)))?;
    let response = client
        .request(Method::GET, url)
        .bearer_auth(api_token)
        .send()
        .await
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?;

    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let response = response
        .error_for_status()
        .map_err(|error| AppError::internal(format!("todoist request: {}", error)))?;
    let bytes = response
        .bytes()
        .await
        .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))?;
    let task = serde_json::from_slice(&bytes)
        .map_err(|error| AppError::internal(format!("todoist decode: {}", error)))?;
    Ok(Some(task))
}

fn closed_todoist_task_snapshot(task: &TodoistTask, now: OffsetDateTime) -> TodoistTask {
    TodoistTask {
        checked: Some(true),
        updated_at: now.format(&Rfc3339).ok(),
        ..task.clone()
    }
}

fn completed_task_after_close(
    current: &TodoistTask,
    refreshed: Option<TodoistTask>,
    now: OffsetDateTime,
) -> TodoistTask {
    refreshed.unwrap_or_else(|| closed_todoist_task_snapshot(current, now))
}

// Keep import identity, options and signal behavior explicit at the persistence boundary.
#[allow(clippy::too_many_arguments)]
async fn persist_todoist_task(
    storage: &Storage,
    existing: Option<&Commitment>,
    item: &TodoistTask,
    connection_id: &IntegrationConnectionId,
    project_name_hint: Option<&str>,
    inbox_project_id: Option<&str>,
    requested_by_node_id: &str,
    emit_signal: bool,
) -> Result<PersistedTodoistTask, AppError> {
    let persisted_inbox_project_id = match inbox_project_id {
        Some(value) => Some(value.to_string()),
        None => load_todoist_settings(storage).await?.inbox_project_id,
    };
    let is_named_inbox = project_name_hint
        .map(|value| value.trim().eq_ignore_ascii_case("Inbox"))
        .unwrap_or(false);
    let is_inbox_project = item.project_id.as_deref() == persisted_inbox_project_id.as_deref()
        || (persisted_inbox_project_id.is_none() && is_named_inbox);
    let timezone = crate::services::timezone::resolve_timezone(storage).await?;
    let resolved_project = if is_inbox_project {
        ResolvedTodoistProject {
            upstream_id: item.project_id.clone(),
            ..ResolvedTodoistProject::default()
        }
    } else {
        resolve_synced_todoist_project(storage, item.project_id.as_deref(), project_name_hint)
            .await?
    };
    let task_fields = typed_todoist_task_fields(item, &resolved_project);
    let source_ref = todoist_source_ref(connection_id, &item.id);
    let project_source_ref = item
        .project_id
        .as_ref()
        .map(|project_id| todoist_source_ref(connection_id, project_id));
    let due_ts = parse_due_timestamp(item, &timezone);
    let due_at = due_ts.and_then(|timestamp| OffsetDateTime::from_unix_timestamp(timestamp).ok());
    let deadline_ts = parse_deadline_timestamp(item, &timezone);
    let deadline_at =
        deadline_ts.and_then(|timestamp| OffsetDateTime::from_unix_timestamp(timestamp).ok());
    let source_id = format!("todoist_{}", item.id);
    let metadata = json!({
        "todoist_id": item.id,
        "labels": item.labels,
        "source_ref": source_ref,
        "project_source_ref": project_source_ref,
        "project_id": task_fields.project_id.as_ref().map(|value| value.as_ref().to_string()),
        "scheduled_for": task_fields.scheduled_for,
        "priority": task_fields.priority,
        "waiting_on": task_fields.waiting_on,
        "review_state": task_fields.review_state,
        "updated_at": item.updated_at,
        "checked": item.checked.unwrap_or(false),
        "is_inbox_project": is_inbox_project,
        "due": item.due,
        "has_due_time": item.due.as_ref().and_then(|due| due.datetime.as_ref()).is_some(),
        "deadline_at": deadline_at.and_then(|value| value.format(&Rfc3339).ok()),
        "deadline": item.deadline,
    });
    let commitment_kind = infer_todoist_kind(item);
    let project_label = if is_inbox_project {
        None
    } else {
        resolved_project
            .project_slug
            .clone()
            .or_else(|| project_name_hint.map(ToOwned::to_owned))
            .or_else(|| item.project_id.clone())
    };
    let commitment_id = if let Some(commitment) = existing {
        storage
            .update_commitment(
                commitment.id.as_ref(),
                Some(item.content.trim()),
                Some(if item.checked.unwrap_or(false) {
                    CommitmentStatus::Done
                } else {
                    CommitmentStatus::Open
                }),
                Some(due_at),
                project_label.as_deref(),
                Some(commitment_kind),
                Some(&metadata),
            )
            .await?;
        if is_inbox_project && commitment.project.is_some() {
            storage
                .set_commitment_project(commitment.id.as_ref(), None)
                .await?;
        }
        commitment.id.as_ref().to_string()
    } else {
        storage
            .insert_commitment(CommitmentInsert {
                text: item.content.clone(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: source_id.clone(),
                status: if item.checked.unwrap_or(false) {
                    CommitmentStatus::Done
                } else {
                    CommitmentStatus::Open
                },
                due_at,
                project: project_label,
                commitment_kind: Some(commitment_kind.to_string()),
                metadata_json: Some(metadata.clone()),
            })
            .await?
            .as_ref()
            .to_string()
    };

    storage
        .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
            id: format!("uor_{}_{}", TODOIST_PROVIDER_KEY, commitment_id),
            family: IntegrationFamily::Tasks,
            provider_key: TODOIST_PROVIDER_KEY.to_string(),
            project_id: task_fields.project_id.clone(),
            local_object_kind: "commitment".to_string(),
            local_object_id: commitment_id.clone(),
            external_id: item.id.clone(),
            external_parent_id: item.project_id.clone(),
            ordering_stamp: OrderingStamp::new(
                item.updated_at
                    .as_deref()
                    .and_then(parse_rfc3339)
                    .unwrap_or_else(now_ts),
                0,
                NodeIdentity::from(normalize_requested_by_node_id(requested_by_node_id)),
            ),
            last_seen_at: OffsetDateTime::now_utc(),
            metadata_json: json!({
                "content": item.content,
                "checked": item.checked.unwrap_or(false),
                "project_id": item.project_id,
                "scheduled_for": task_fields.scheduled_for,
                "priority": task_fields.priority,
                "waiting_on": task_fields.waiting_on,
                "review_state": task_fields.review_state,
                "updated_at": item.updated_at,
                "labels": item.labels,
            }),
        })
        .await?;

    if emit_signal {
        storage
            .insert_signal(SignalInsert {
                signal_type: "external_task".to_string(),
                source: TODOIST_PROVIDER_KEY.to_string(),
                source_ref: Some(todoist_signal_source_ref(item, due_ts)),
                timestamp: now_ts(),
                payload_json: Some(json!({
                    "task_id": item.id,
                    "text": item.content,
                    "completed": item.checked.unwrap_or(false),
                    "source_ref": source_ref,
                    "project_source_ref": project_source_ref,
                    "labels": item.labels,
                    "project_id": task_fields.project_id.as_ref().map(|value| value.as_ref().to_string()),
                    "scheduled_for": task_fields.scheduled_for,
                    "priority": task_fields.priority,
                    "waiting_on": task_fields.waiting_on,
                "review_state": task_fields.review_state,
                "upstream_project_id": item.project_id,
                "is_inbox_project": is_inbox_project,
            })),
            })
            .await?;
    }

    Ok(PersistedTodoistTask {
        commitment_id,
        source_ref,
    })
}

async fn resolve_synced_todoist_project(
    storage: &Storage,
    upstream_project_id: Option<&str>,
    project_name_hint: Option<&str>,
) -> Result<ResolvedTodoistProject, AppError> {
    if let Some(upstream_project_id) = upstream_project_id {
        if let Some(project) = storage
            .get_project_by_upstream_id(TODOIST_PROVIDER_KEY, upstream_project_id)
            .await?
        {
            return Ok(ResolvedTodoistProject {
                project_id: Some(project.id),
                project_slug: Some(project.slug),
                display_name: Some(project.name),
                upstream_id: Some(upstream_project_id.to_string()),
            });
        }
    }

    if let Some(project_name_hint) = project_name_hint {
        let normalized_slug = normalize_project_slug(project_name_hint);
        if let Some(project) = storage.get_project_by_slug(&normalized_slug).await? {
            return Ok(ResolvedTodoistProject {
                project_id: Some(project.id),
                project_slug: Some(project.slug),
                display_name: Some(project.name),
                upstream_id: upstream_project_id.map(ToOwned::to_owned),
            });
        }
    }

    Ok(ResolvedTodoistProject {
        project_id: None,
        project_slug: project_name_hint.map(normalize_project_slug),
        display_name: project_name_hint.map(ToOwned::to_owned),
        upstream_id: upstream_project_id.map(ToOwned::to_owned),
    })
}

async fn resolve_local_project(
    storage: &Storage,
    local_project_id: Option<&str>,
) -> Result<ResolvedTodoistProject, AppError> {
    let Some(local_project_id) = local_project_id else {
        return Ok(ResolvedTodoistProject::default());
    };
    let project = storage
        .get_project(local_project_id.trim())
        .await?
        .ok_or_else(|| AppError::not_found("local project not found"))?;
    let upstream_id = project
        .upstream_ids
        .get(TODOIST_PROVIDER_KEY)
        .cloned()
        .ok_or_else(|| AppError::bad_request("project is missing todoist upstream_ids mapping"))?;
    Ok(ResolvedTodoistProject {
        project_id: Some(project.id),
        project_slug: Some(project.slug),
        display_name: Some(project.name),
        upstream_id: Some(upstream_id),
    })
}

fn typed_todoist_task_fields(
    task: &TodoistTask,
    resolved_project: &ResolvedTodoistProject,
) -> TodoistTaskFields {
    let label_state = parse_todoist_labels(&task.labels);
    TodoistTaskFields {
        project_id: resolved_project.project_id.clone(),
        scheduled_for: task
            .due
            .as_ref()
            .and_then(|due| due.datetime.as_ref().or(due.date.as_ref()))
            .cloned()
            .or(label_state.scheduled_for),
        priority: task.priority.or(label_state.priority),
        waiting_on: label_state.waiting_on,
        review_state: label_state.review_state,
    }
}

fn parse_todoist_labels(labels: &[String]) -> TodoistLabelState {
    let mut state = TodoistLabelState::default();
    for label in labels {
        let lower = label.trim().to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix(WAITING_ON_LABEL_PREFIX) {
            state.waiting_on = normalize_optional(value.to_string());
        } else if let Some(value) = lower.strip_prefix(REVIEW_STATE_LABEL_PREFIX) {
            state.review_state = normalize_optional(value.to_string());
        } else if let Some(value) = label.trim().strip_prefix(SCHEDULED_FOR_LABEL_PREFIX) {
            state.scheduled_for = normalize_optional(value.to_string());
        } else if let Some(value) = lower.strip_prefix(PRIORITY_LABEL_PREFIX) {
            state.priority = value.parse::<u8>().ok();
        }
    }
    state
}

fn todoist_requested_payload(
    mutation: &TodoistTaskMutation,
    commitment_id: Option<&str>,
) -> JsonValue {
    json!({
        "commitment_id": commitment_id,
        "content": mutation.content,
        "project_id": mutation.project_id,
        "scheduled_for": mutation.scheduled_for,
        "priority": mutation.priority,
        "waiting_on": mutation.waiting_on,
        "review_state": mutation.review_state,
        "tags": mutation.tags,
    })
}

fn todoist_upstream_payload(
    mutation: &TodoistTaskMutation,
    resolved_project: Option<&ResolvedTodoistProject>,
    current: Option<&TodoistTask>,
) -> Result<JsonValue, AppError> {
    let mut body = serde_json::Map::new();
    if let Some(content) = mutation.content.as_deref() {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return Err(AppError::bad_request(
                "todoist task content must not be empty",
            ));
        }
        body.insert(
            "content".to_string(),
            JsonValue::String(trimmed.to_string()),
        );
    }
    if mutation.project_id.is_some() {
        body.insert(
            "project_id".to_string(),
            resolved_project
                .and_then(|project| project.upstream_id.clone())
                .map(JsonValue::String)
                .unwrap_or(JsonValue::Null),
        );
    }
    if let Some(scheduled_for) = mutation.scheduled_for.as_deref() {
        body.insert(
            "due_string".to_string(),
            JsonValue::String(scheduled_for.trim().to_string()),
        );
    }
    if let Some(priority) = mutation.priority {
        body.insert("priority".to_string(), json!(priority));
    }
    let labels = todoist_compatibility_labels(
        current.map(|task| task.labels.as_slice()).unwrap_or(&[]),
        mutation.tags.as_deref(),
        mutation.waiting_on.as_deref(),
        mutation.review_state.as_deref(),
    );
    if mutation.tags.is_some()
        || !labels.is_empty()
        || mutation.waiting_on.is_some()
        || mutation.review_state.is_some()
    {
        body.insert("labels".to_string(), json!(labels));
    }
    Ok(JsonValue::Object(body))
}

fn todoist_compatibility_labels(
    existing_labels: &[String],
    requested_tags: Option<&[String]>,
    waiting_on: Option<&str>,
    review_state: Option<&str>,
) -> Vec<String> {
    let mut labels = requested_tags
        .map(|tags| {
            tags.iter()
                .filter_map(|label| normalize_optional(label.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| {
            existing_labels
                .iter()
                .filter(|label| {
                    let lower = label.to_ascii_lowercase();
                    !lower.starts_with(WAITING_ON_LABEL_PREFIX)
                        && !lower.starts_with(REVIEW_STATE_LABEL_PREFIX)
                        && !lower.starts_with(SCHEDULED_FOR_LABEL_PREFIX)
                        && !lower.starts_with(PRIORITY_LABEL_PREFIX)
                })
                .cloned()
                .collect::<Vec<_>>()
        });
    if let Some(waiting_on) = waiting_on.and_then(|value| normalize_optional(value.to_string())) {
        labels.push(format!("{WAITING_ON_LABEL_PREFIX}{waiting_on}"));
    }
    if let Some(review_state) = review_state.and_then(|value| normalize_optional(value.to_string()))
    {
        labels.push(format!("{REVIEW_STATE_LABEL_PREFIX}{review_state}"));
    }
    labels.sort();
    labels.dedup();
    labels
}

fn detect_upstream_conflict(
    upstream_ref: &UpstreamObjectRefRecord,
    current: &TodoistTask,
) -> Option<ConflictCaseKind> {
    // Conflict kinds stay explicit for operator review: `stale_write` on updated_at drift,
    // `upstream_vs_local` when the synced task payload no longer matches local state.
    let current_payload = todoist_task_payload(current);
    let previous_updated_at = upstream_ref
        .metadata_json
        .get("updated_at")
        .and_then(JsonValue::as_str);
    let current_updated_at = current.updated_at.as_deref();
    if previous_updated_at.is_some() && previous_updated_at != current_updated_at {
        return Some(ConflictCaseKind::StaleWrite);
    }

    for key in [
        "content",
        "checked",
        "project_id",
        "scheduled_for",
        "priority",
        "labels",
    ] {
        if upstream_ref.metadata_json.get(key) != current_payload.get(key) {
            return Some(ConflictCaseKind::UpstreamVsLocal);
        }
    }

    None
}

fn todoist_task_payload(task: &TodoistTask) -> JsonValue {
    json!({
        "id": task.id,
        "content": task.content,
        "checked": task.checked.unwrap_or(false),
        "project_id": task.project_id,
        "scheduled_for": task
            .due
            .as_ref()
            .and_then(|due| due.datetime.as_ref().or(due.date.as_ref())),
        "priority": task.priority,
        "labels": task.labels,
        "updated_at": task.updated_at,
    })
}

fn upstream_ref_target(
    upstream_ref: &UpstreamObjectRefRecord,
    connection_id: Option<IntegrationConnectionId>,
) -> WritebackTargetRef {
    WritebackTargetRef {
        family: upstream_ref.family,
        provider_key: upstream_ref.provider_key.clone(),
        project_id: upstream_ref.project_id.clone(),
        connection_id,
        external_id: Some(upstream_ref.external_id.clone()),
    }
}

fn infer_todoist_kind(task: &TodoistTask) -> &'static str {
    let content_lower = task.content.to_lowercase();
    let labels: Vec<String> = task
        .labels
        .iter()
        .map(|label| label.to_lowercase())
        .collect();
    if labels.iter().any(|label| label == "health")
        || content_lower.contains("meds")
        || content_lower.contains("medication")
    {
        "medication"
    } else {
        "todo"
    }
}

fn parse_due_timestamp(
    task: &TodoistTask,
    timezone: &crate::services::timezone::ResolvedTimeZone,
) -> Option<i64> {
    task.due
        .as_ref()
        .and_then(|due| due.datetime.as_deref().or(due.date.as_deref()))
        .and_then(|value| parse_todoist_datetime(value, timezone))
}

fn parse_deadline_timestamp(
    task: &TodoistTask,
    timezone: &crate::services::timezone::ResolvedTimeZone,
) -> Option<i64> {
    task.deadline
        .as_ref()
        .and_then(|deadline| deadline.datetime.as_deref().or(deadline.date.as_deref()))
        .and_then(|value| parse_todoist_datetime(value, timezone))
}

fn parse_todoist_datetime(
    value: &str,
    timezone: &crate::services::timezone::ResolvedTimeZone,
) -> Option<i64> {
    let trimmed = value.trim();
    if has_explicit_timezone(trimmed) {
        return parse_iso_datetime(trimmed);
    }
    if trimmed.len() == 10 {
        return parse_iso_datetime(trimmed);
    }
    parse_floating_local_datetime(trimmed, timezone)
}

fn has_explicit_timezone(value: &str) -> bool {
    value.ends_with('Z')
        || value
            .get(10..)
            .is_some_and(|time_part| time_part.contains('+') || time_part.contains('-'))
}

fn parse_floating_local_datetime(
    value: &str,
    timezone: &crate::services::timezone::ResolvedTimeZone,
) -> Option<i64> {
    let date_part = value.get(0..10)?;
    let time_part = value.get(11..)?;
    let ymd = date_part.split('-').collect::<Vec<_>>();
    if ymd.len() != 3 {
        return None;
    }
    let year = ymd[0].parse::<i32>().ok()?;
    let month = ymd[1].parse::<u8>().ok()?;
    let day = ymd[2].parse::<u8>().ok()?;
    let hms = time_part.split(':').collect::<Vec<_>>();
    if hms.len() < 2 {
        return None;
    }
    let hour = hms.first().and_then(|value| value.parse::<u8>().ok())?;
    let minute = hms.get(1).and_then(|value| value.parse::<u8>().ok())?;
    let second = hms
        .get(2)
        .and_then(|value| value.parse::<u8>().ok())
        .unwrap_or(0);
    let date = Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()?;
    let time = Time::from_hms(hour, minute, second).ok()?;
    crate::services::timezone::local_datetime_timestamp(timezone, date, time).ok()
}

fn todoist_signal_source_ref(task: &TodoistTask, due_ts: Option<i64>) -> String {
    let state = if task.checked.unwrap_or(false) {
        "done"
    } else {
        "open"
    };
    format!(
        "todoist:{}:{}:{}:{}",
        task.id,
        state,
        task.content.trim(),
        due_ts
            .map(|timestamp| timestamp.to_string())
            .unwrap_or_else(|| "-".to_string())
    )
}

fn todoist_source_ref(
    connection_id: &IntegrationConnectionId,
    external_id: &str,
) -> IntegrationSourceRef {
    IntegrationSourceRef {
        family: IntegrationFamily::Tasks,
        provider_key: TODOIST_PROVIDER_KEY.to_string(),
        connection_id: connection_id.clone(),
        external_id: external_id.to_string(),
    }
}

fn normalize_project_slug(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut last_dash = false;
    for ch in name.trim().chars() {
        let normalized = ch.to_ascii_lowercase();
        if normalized.is_ascii_alphanumeric() {
            slug.push(normalized);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

#[derive(Debug, Clone, Copy)]
enum TodoistExistingAction {
    Complete,
    Reopen,
}

async fn plan_existing_todoist_task(
    storage: &Storage,
    requested_by_node_id: &str,
    commitment_id: &str,
    action: TodoistExistingAction,
) -> Result<TodoistWritePlan, AppError> {
    let settings = load_todoist_settings(storage).await?;
    ensure_write_capability(&settings, TodoistWriteCapability::CompletionStatus)?;
    let connection_id = ensure_todoist_connection(storage).await?;
    let commitment = storage
        .get_commitment_by_id(commitment_id.trim())
        .await?
        .ok_or_else(|| AppError::not_found("todoist commitment not found"))?;
    let upstream_ref = storage
        .get_upstream_object_ref("commitment", commitment.id.as_ref())
        .await?
        .ok_or_else(|| AppError::bad_request("todoist commitment has no upstream source ref"))?;
    let target = upstream_ref_target(&upstream_ref, Some(connection_id.clone()));
    let provenance = vec![todoist_source_ref(
        &connection_id,
        &upstream_ref.external_id,
    )];
    let requested_payload = json!({
        "commitment_id": commitment.id,
        "external_id": upstream_ref.external_id,
        "action": match action {
            TodoistExistingAction::Complete => "todoist_complete_task",
            TodoistExistingAction::Reopen => "todoist_reopen_task",
        },
    });
    let execution = match action {
        TodoistExistingAction::Complete => TodoistWriteExecutionPlan::Complete {
            connection_id,
            commitment,
            upstream_ref,
        },
        TodoistExistingAction::Reopen => TodoistWriteExecutionPlan::Reopen {
            connection_id,
            commitment,
            upstream_ref,
        },
    };
    Ok(TodoistWritePlan {
        target,
        requested_payload,
        provenance,
        requested_by_node_id: normalize_requested_by_node_id(requested_by_node_id),
        execution,
    })
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct TodoistTask {
    id: String,
    content: String,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    priority: Option<u8>,
    #[serde(default)]
    checked: Option<bool>,
    #[serde(default)]
    due: Option<TodoistDue>,
    #[serde(default)]
    deadline: Option<TodoistDue>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct TodoistDue {
    #[serde(default)]
    pub(crate) date: Option<String>,
    #[serde(default)]
    pub(crate) datetime: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TodoistProject {
    id: String,
    name: String,
    #[serde(default, alias = "inbox_project")]
    is_inbox_project: bool,
}

#[derive(Debug, Deserialize)]
struct TodoistPage<T> {
    results: Vec<T>,
    #[serde(default)]
    next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TodoistCompletedPage {
    #[serde(default)]
    items: Vec<TodoistCompletedTaskSnapshot>,
    #[serde(default)]
    next_cursor: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vel_core::{ProjectFamily, ProjectProvisionRequest, ProjectRootRef, ProjectStatus};

    #[test]
    fn parses_typed_todoist_label_fields_at_adapter_boundary() {
        let parsed = parse_todoist_labels(&[
            "waiting_on:alex".to_string(),
            "review_state:needs_review".to_string(),
            "priority:4".to_string(),
            "scheduled_for:2026-03-20".to_string(),
        ]);

        assert_eq!(parsed.waiting_on.as_deref(), Some("alex"));
        assert_eq!(parsed.review_state.as_deref(), Some("needs_review"));
        assert_eq!(parsed.priority, Some(4));
        assert_eq!(parsed.scheduled_for.as_deref(), Some("2026-03-20"));
    }

    #[test]
    fn parses_date_only_todoist_due_values() {
        let task = TodoistTask {
            id: "task_1".to_string(),
            content: "Follow up".to_string(),
            labels: vec![],
            project_id: None,
            priority: None,
            checked: Some(false),
            due: Some(TodoistDue {
                date: Some("2026-03-22".to_string()),
                datetime: None,
            }),
            deadline: None,
            updated_at: None,
        };

        let timezone = crate::services::timezone::ResolvedTimeZone::utc();
        let due_ts = parse_due_timestamp(&task, &timezone).expect("date-only due should parse");
        let due_at = OffsetDateTime::from_unix_timestamp(due_ts).expect("valid timestamp");
        assert_eq!(due_at.date().to_string(), "2026-03-22");
        assert_eq!(due_at.time().to_string(), "0:00:00.0");
    }

    #[test]
    fn parses_floating_todoist_due_datetime_in_local_timezone() {
        let task = TodoistTask {
            id: "task_1".to_string(),
            content: "Take bedtime pills".to_string(),
            labels: vec![],
            project_id: None,
            priority: None,
            checked: Some(false),
            due: Some(TodoistDue {
                date: Some("2026-04-30T23:00:00".to_string()),
                datetime: None,
            }),
            deadline: None,
            updated_at: None,
        };
        let timezone = crate::services::timezone::ResolvedTimeZone::parse("America/Denver")
            .expect("timezone should parse");

        let due_ts = parse_due_timestamp(&task, &timezone).expect("floating due should parse");
        let due_at = OffsetDateTime::from_unix_timestamp(due_ts).expect("valid timestamp");

        assert_eq!(due_at.date().to_string(), "2026-05-01");
        assert_eq!(due_at.time().to_string(), "5:00:00.0");
    }

    #[tokio::test]
    async fn resolves_synced_projects_by_todoist_upstream_id_before_slug_fallback() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let now = OffsetDateTime::now_utc();
        storage
            .create_project(vel_core::ProjectRecord {
                id: "proj_local".to_string().into(),
                slug: "legacy-runtime".to_string(),
                name: "Legacy Runtime".to_string(),
                family: ProjectFamily::Work,
                status: ProjectStatus::Active,
                primary_repo: ProjectRootRef {
                    path: "/tmp/runtime".to_string(),
                    label: "runtime".to_string(),
                    kind: "repo".to_string(),
                },
                primary_notes_root: ProjectRootRef {
                    path: "/tmp/runtime-notes".to_string(),
                    label: "runtime-notes".to_string(),
                    kind: "notes_root".to_string(),
                },
                secondary_repos: vec![],
                secondary_notes_roots: vec![],
                upstream_ids: [("todoist".to_string(), "todo-proj-1".to_string())]
                    .into_iter()
                    .collect(),
                pending_provision: ProjectProvisionRequest::default(),
                created_at: now,
                updated_at: now,
                archived_at: None,
            })
            .await
            .unwrap();

        let resolved =
            resolve_synced_todoist_project(&storage, Some("todo-proj-1"), Some("legacy runtime"))
                .await
                .unwrap();

        assert_eq!(
            resolved.project_id.as_ref().map(|value| value.as_ref()),
            Some("proj_local")
        );
        assert_eq!(resolved.project_slug.as_deref(), Some("legacy-runtime"));
    }

    #[tokio::test]
    async fn persist_todoist_task_treats_real_inbox_project_as_unprojected() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .set_setting(
                TODOIST_SETTINGS_KEY,
                &json!({
                    "inbox_project_id": "todo-inbox-1"
                }),
            )
            .await
            .unwrap();
        let connection_id = ensure_todoist_connection(&storage).await.unwrap();
        let task = TodoistTask {
            id: "task_inbox_1".to_string(),
            content: "Inbox follow up".to_string(),
            labels: vec![],
            project_id: Some("todo-inbox-1".to_string()),
            priority: None,
            checked: Some(false),
            due: None,
            deadline: None,
            updated_at: None,
        };

        let persisted = persist_todoist_task(
            &storage,
            None,
            &task,
            &connection_id,
            Some("Inbox"),
            None,
            DEFAULT_ORDERING_NODE_ID,
            true,
        )
        .await
        .unwrap();

        let commitment = storage
            .get_commitment_by_id(&persisted.commitment_id)
            .await
            .unwrap()
            .expect("persisted commitment should exist");
        assert_eq!(commitment.project, None);
        assert_eq!(
            commitment.metadata_json["is_inbox_project"].as_bool(),
            Some(true)
        );
    }

    #[tokio::test]
    async fn persist_todoist_task_uses_sync_discovered_inbox_project_without_saved_settings() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let connection_id = ensure_todoist_connection(&storage).await.unwrap();
        let task = TodoistTask {
            id: "task_inbox_sync_1".to_string(),
            content: "Inbox during sync".to_string(),
            labels: vec![],
            project_id: Some("todo-inbox-1".to_string()),
            priority: None,
            checked: Some(false),
            due: None,
            deadline: None,
            updated_at: None,
        };

        let persisted = persist_todoist_task(
            &storage,
            None,
            &task,
            &connection_id,
            Some("Inbox"),
            Some("todo-inbox-1"),
            DEFAULT_ORDERING_NODE_ID,
            true,
        )
        .await
        .unwrap();

        let commitment = storage
            .get_commitment_by_id(&persisted.commitment_id)
            .await
            .unwrap()
            .expect("persisted commitment should exist");
        assert_eq!(commitment.project, None);
        assert_eq!(
            commitment.metadata_json["is_inbox_project"].as_bool(),
            Some(true)
        );
    }

    #[tokio::test]
    async fn persist_todoist_task_clears_stale_inbox_project_on_update() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let connection_id = ensure_todoist_connection(&storage).await.unwrap();
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Inbox during sync".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_inbox_sync_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("inbox".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({})),
            })
            .await
            .unwrap();
        let existing = storage
            .get_commitment_by_id(commitment_id.as_ref())
            .await
            .unwrap()
            .expect("existing commitment should exist");
        let task = TodoistTask {
            id: "task_inbox_sync_1".to_string(),
            content: "Inbox during sync".to_string(),
            labels: vec![],
            project_id: Some("todo-inbox-1".to_string()),
            priority: None,
            checked: Some(false),
            due: None,
            deadline: None,
            updated_at: None,
        };

        let persisted = persist_todoist_task(
            &storage,
            Some(&existing),
            &task,
            &connection_id,
            Some("Inbox"),
            Some("todo-inbox-1"),
            DEFAULT_ORDERING_NODE_ID,
            true,
        )
        .await
        .unwrap();

        let updated = storage
            .get_commitment_by_id(&persisted.commitment_id)
            .await
            .unwrap()
            .expect("updated commitment should exist");
        assert_eq!(updated.project, None);
        assert_eq!(
            updated.metadata_json["is_inbox_project"].as_bool(),
            Some(true)
        );
    }

    #[tokio::test]
    async fn todoist_sync_matches_legacy_metadata_id_and_clears_removed_due_date() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let connection_id = ensure_todoist_connection(&storage).await.unwrap();
        let overdue = OffsetDateTime::now_utc() - time::Duration::days(2);
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Old overdue task".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "legacy_source_id".to_string(),
                status: CommitmentStatus::Open,
                due_at: Some(overdue),
                project: Some("old".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_due_removed" })),
            })
            .await
            .unwrap();
        let existing_commitments = storage
            .list_commitments(None, None, None, 100)
            .await
            .unwrap();
        let task = TodoistTask {
            id: "task_due_removed".to_string(),
            content: "Old overdue task".to_string(),
            labels: vec![],
            project_id: Some("todo-proj-1".to_string()),
            priority: Some(1),
            checked: Some(false),
            due: None,
            deadline: None,
            updated_at: Some("2026-03-20T10:00:00Z".to_string()),
        };
        let source_id = format!("todoist_{}", task.id);
        let existing =
            find_existing_todoist_commitment(&existing_commitments, &source_id, &task.id)
                .expect("legacy metadata todoist_id should match existing commitment");

        let persisted = persist_todoist_task(
            &storage,
            Some(existing),
            &task,
            &connection_id,
            Some("Project"),
            None,
            DEFAULT_ORDERING_NODE_ID,
            true,
        )
        .await
        .unwrap();

        assert_eq!(persisted.commitment_id, commitment_id.as_ref());
        assert_eq!(
            storage
                .list_commitments(None, None, None, 100)
                .await
                .unwrap()
                .len(),
            1
        );
        let updated = storage
            .get_commitment_by_id(commitment_id.as_ref())
            .await
            .unwrap()
            .expect("updated commitment should exist");
        assert_eq!(updated.text, "Old overdue task");
        assert_eq!(updated.due_at, None);
        assert_eq!(updated.status, CommitmentStatus::Open);
    }

    #[tokio::test]
    async fn todoist_sync_cancels_duplicate_stale_overdue_commitments() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let connection_id = ensure_todoist_connection(&storage).await.unwrap();
        let overdue = OffsetDateTime::now_utc() - time::Duration::days(3);
        let stale_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Stale duplicate".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "legacy_source_id".to_string(),
                status: CommitmentStatus::Open,
                due_at: Some(overdue),
                project: Some("old".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_duplicate" })),
            })
            .await
            .unwrap();
        let canonical_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Current task".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_duplicate".to_string(),
                status: CommitmentStatus::Open,
                due_at: Some(overdue),
                project: Some("current".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_duplicate" })),
            })
            .await
            .unwrap();
        let existing_commitments = storage
            .list_commitments(None, None, None, 100)
            .await
            .unwrap();
        let task = TodoistTask {
            id: "task_duplicate".to_string(),
            content: "Current task".to_string(),
            labels: vec![],
            project_id: Some("todo-proj-1".to_string()),
            priority: Some(1),
            checked: Some(false),
            due: None,
            deadline: None,
            updated_at: Some("2026-03-20T10:00:00Z".to_string()),
        };
        let source_id = format!("todoist_{}", task.id);
        let existing =
            find_existing_todoist_commitment(&existing_commitments, &source_id, &task.id)
                .expect("canonical source_id should be preferred");

        let persisted = persist_todoist_task(
            &storage,
            Some(existing),
            &task,
            &connection_id,
            Some("Project"),
            None,
            DEFAULT_ORDERING_NODE_ID,
            true,
        )
        .await
        .unwrap();
        cancel_duplicate_todoist_commitments(
            &storage,
            &existing_commitments,
            &persisted.commitment_id,
            &source_id,
            &task.id,
        )
        .await
        .unwrap();

        assert_eq!(persisted.commitment_id, canonical_id.as_ref());
        let canonical = storage
            .get_commitment_by_id(canonical_id.as_ref())
            .await
            .unwrap()
            .expect("canonical commitment should exist");
        assert_eq!(canonical.status, CommitmentStatus::Open);
        assert_eq!(canonical.due_at, None);

        let stale = storage
            .get_commitment_by_id(stale_id.as_ref())
            .await
            .unwrap()
            .expect("stale commitment should exist");
        assert_eq!(stale.status, CommitmentStatus::Cancelled);
        assert_eq!(stale.due_at, None);
        assert_eq!(
            stale.metadata_json["duplicate_of_commitment_id"].as_str(),
            Some(canonical_id.as_ref())
        );
    }

    #[tokio::test]
    async fn todoist_sync_cancels_open_commitments_missing_from_active_tasks() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let stale_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Moved upstream".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_missing_task".to_string(),
                status: CommitmentStatus::Open,
                due_at: Some(OffsetDateTime::now_utc() - time::Duration::days(1)),
                project: Some("old".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "missing_task" })),
            })
            .await
            .unwrap();
        storage
            .insert_commitment(CommitmentInsert {
                text: "Still active".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_active_task".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("current".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "active_task" })),
            })
            .await
            .unwrap();
        let commitments = storage
            .list_commitments(None, None, None, 100)
            .await
            .unwrap();
        let active_todoist_ids = HashSet::from(["active_task".to_string()]);

        cancel_missing_todoist_commitments(&storage, &commitments, &active_todoist_ids)
            .await
            .unwrap();

        let stale = storage
            .get_commitment_by_id(stale_id.as_ref())
            .await
            .unwrap()
            .expect("stale commitment should exist");
        assert_eq!(stale.status, CommitmentStatus::Cancelled);
        assert_eq!(stale.due_at, None);
        assert_eq!(
            stale.metadata_json["missing_resolution"].as_str(),
            Some("todoist_sync_missing_from_active_tasks")
        );
    }

    #[tokio::test]
    async fn todoist_update_task_rejects_due_date_write_when_disabled() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .set_setting(
                TODOIST_SETTINGS_KEY,
                &json!({
                    "write_capabilities": {
                        "completion_status": true,
                        "due_date": false,
                        "tags": false
                    }
                }),
            )
            .await
            .unwrap();
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Follow up".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("runtime".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_1" })),
            })
            .await
            .unwrap();
        storage
            .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
                id: "uor_task_due_disabled".to_string(),
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: None,
                local_object_kind: "commitment".to_string(),
                local_object_id: commitment_id.as_ref().to_string(),
                external_id: "task_1".to_string(),
                external_parent_id: Some("todo-proj-1".to_string()),
                ordering_stamp: OrderingStamp::new(
                    1,
                    0,
                    NodeIdentity::from(DEFAULT_ORDERING_NODE_ID.to_string()),
                ),
                last_seen_at: OffsetDateTime::now_utc(),
                metadata_json: json!({
                    "content": "Follow up",
                    "checked": false,
                    "project_id": "todo-proj-1",
                    "updated_at": "2026-03-18T08:00:00Z"
                }),
            })
            .await
            .unwrap();

        let error = plan_todoist_update_task(
            &storage,
            "node-local",
            commitment_id.as_ref(),
            TodoistTaskMutation {
                scheduled_for: Some("2026-03-28".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect_err("due-date write should be blocked");

        assert!(error.to_string().contains("due date writeback is disabled"));
    }

    #[tokio::test]
    async fn todoist_update_task_rejects_tag_write_when_disabled() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .set_setting(
                TODOIST_SETTINGS_KEY,
                &json!({
                    "write_capabilities": {
                        "completion_status": true,
                        "due_date": true,
                        "tags": false
                    }
                }),
            )
            .await
            .unwrap();
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Follow up".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("runtime".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_1" })),
            })
            .await
            .unwrap();
        storage
            .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
                id: "uor_task_tags_disabled".to_string(),
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: None,
                local_object_kind: "commitment".to_string(),
                local_object_id: commitment_id.as_ref().to_string(),
                external_id: "task_1".to_string(),
                external_parent_id: Some("todo-proj-1".to_string()),
                ordering_stamp: OrderingStamp::new(
                    1,
                    0,
                    NodeIdentity::from(DEFAULT_ORDERING_NODE_ID.to_string()),
                ),
                last_seen_at: OffsetDateTime::now_utc(),
                metadata_json: json!({
                    "content": "Follow up",
                    "checked": false,
                    "project_id": "todo-proj-1",
                    "updated_at": "2026-03-18T08:00:00Z"
                }),
            })
            .await
            .unwrap();

        let error = plan_todoist_update_task(
            &storage,
            "node-local",
            commitment_id.as_ref(),
            TodoistTaskMutation {
                tags: Some(vec!["focus".to_string()]),
                ..Default::default()
            },
        )
        .await
        .expect_err("tag write should be blocked");

        assert!(error.to_string().contains("tags writeback is disabled"));
    }

    #[tokio::test]
    async fn todoist_complete_task_rejects_completion_write_when_disabled() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .set_setting(
                TODOIST_SETTINGS_KEY,
                &json!({
                    "write_capabilities": {
                        "completion_status": false,
                        "due_date": true,
                        "tags": false
                    }
                }),
            )
            .await
            .unwrap();
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Follow up".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("runtime".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_1" })),
            })
            .await
            .unwrap();
        storage
            .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
                id: "uor_task_completion_disabled".to_string(),
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: None,
                local_object_kind: "commitment".to_string(),
                local_object_id: commitment_id.as_ref().to_string(),
                external_id: "task_1".to_string(),
                external_parent_id: Some("todo-proj-1".to_string()),
                ordering_stamp: OrderingStamp::new(
                    1,
                    0,
                    NodeIdentity::from(DEFAULT_ORDERING_NODE_ID.to_string()),
                ),
                last_seen_at: OffsetDateTime::now_utc(),
                metadata_json: json!({
                    "content": "Follow up",
                    "checked": false,
                    "project_id": "todo-proj-1",
                    "updated_at": "2026-03-18T08:00:00Z"
                }),
            })
            .await
            .unwrap();

        let error = plan_todoist_complete_task(&storage, "node-local", commitment_id.as_ref())
            .await
            .expect_err("completion write should be blocked");

        assert!(error
            .to_string()
            .contains("completion status writeback is disabled"));
    }

    #[tokio::test]
    async fn todoist_write_plan_detects_stale_write_conflicts() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .set_secret_setting(TODOIST_SECRETS_KEY, &json!({ "api_token": "todo-token" }))
            .await
            .unwrap();
        let _connection_id = ensure_todoist_connection(&storage).await.unwrap();
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Follow up".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("runtime".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_1" })),
            })
            .await
            .unwrap();
        storage
            .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
                id: "uor_task_1".to_string(),
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: None,
                local_object_kind: "commitment".to_string(),
                local_object_id: commitment_id.as_ref().to_string(),
                external_id: "task_1".to_string(),
                external_parent_id: Some("todo-proj-1".to_string()),
                ordering_stamp: OrderingStamp::new(
                    1,
                    0,
                    NodeIdentity::from(DEFAULT_ORDERING_NODE_ID.to_string()),
                ),
                last_seen_at: OffsetDateTime::now_utc(),
                metadata_json: json!({
                    "content": "Follow up",
                    "checked": false,
                    "labels": [],
                    "project_id": "todo-proj-1",
                    "scheduled_for": "2026-03-19",
                    "priority": 2,
                    "updated_at": "2026-03-18T08:00:00Z"
                }),
            })
            .await
            .unwrap();
        let plan = plan_todoist_update_task(
            &storage,
            "node-local",
            commitment_id.as_ref(),
            TodoistTaskMutation {
                content: Some("Follow up now".to_string()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let TodoistWriteExecutionPlan::Update { upstream_ref, .. } = &plan.execution else {
            panic!("expected update plan");
        };
        let current = TodoistTask {
            id: "task_1".to_string(),
            content: "Follow up".to_string(),
            project_id: Some("todo-proj-1".to_string()),
            priority: Some(2),
            labels: vec![],
            deadline: None,
            due: Some(TodoistDue {
                date: Some("2026-03-19".to_string()),
                datetime: None,
            }),
            checked: Some(false),
            updated_at: Some("2026-03-18T09:00:00Z".to_string()),
        };

        assert_eq!(
            detect_upstream_conflict(upstream_ref, &current),
            Some(ConflictCaseKind::StaleWrite)
        );
    }

    #[tokio::test]
    async fn todoist_write_plan_applies_updates_and_preserves_commitment_identity() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
            .set_secret_setting(TODOIST_SECRETS_KEY, &json!({ "api_token": "todo-token" }))
            .await
            .unwrap();
        storage
            .set_setting(
                TODOIST_SETTINGS_KEY,
                &json!({
                    "write_capabilities": {
                        "completion_status": true,
                        "due_date": true,
                        "tags": true
                    }
                }),
            )
            .await
            .unwrap();
        let commitment_id = storage
            .insert_commitment(CommitmentInsert {
                text: "Follow up".to_string(),
                source_type: TODOIST_PROVIDER_KEY.to_string(),
                source_id: "todoist_task_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("runtime".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({ "todoist_id": "task_1" })),
            })
            .await
            .unwrap();
        storage
            .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
                id: "uor_task_1".to_string(),
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: None,
                local_object_kind: "commitment".to_string(),
                local_object_id: commitment_id.as_ref().to_string(),
                external_id: "task_1".to_string(),
                external_parent_id: Some("todo-proj-1".to_string()),
                ordering_stamp: OrderingStamp::new(
                    1,
                    0,
                    NodeIdentity::from(DEFAULT_ORDERING_NODE_ID.to_string()),
                ),
                last_seen_at: OffsetDateTime::now_utc(),
                metadata_json: json!({
                    "content": "Follow up",
                    "checked": false,
                    "labels": [],
                    "project_id": "todo-proj-1",
                    "scheduled_for": "2026-03-19",
                    "priority": 2,
                    "updated_at": "2026-03-18T08:00:00Z"
                }),
            })
            .await
            .unwrap();
        let plan = plan_todoist_update_task(
            &storage,
            "node-local",
            commitment_id.as_ref(),
            TodoistTaskMutation {
                content: Some("Follow up today".to_string()),
                waiting_on: Some("alex".to_string()),
                review_state: Some("needs_review".to_string()),
                tags: Some(vec!["focus".to_string(), "ops".to_string()]),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let TodoistWriteExecutionPlan::Update {
            connection_id,
            commitment,
            mutation,
            ..
        } = &plan.execution
        else {
            panic!("expected update plan");
        };
        let current = TodoistTask {
            id: "task_1".to_string(),
            content: "Follow up".to_string(),
            project_id: Some("todo-proj-1".to_string()),
            priority: Some(2),
            labels: vec![],
            deadline: None,
            due: Some(TodoistDue {
                date: Some("2026-03-19".to_string()),
                datetime: None,
            }),
            checked: Some(false),
            updated_at: Some("2026-03-18T08:00:00Z".to_string()),
        };
        let payload = todoist_upstream_payload(mutation, None, Some(&current)).unwrap();
        assert_eq!(payload["content"], "Follow up today");
        assert_eq!(
            payload["labels"],
            json!([
                "focus",
                "ops",
                "review_state:needs_review",
                "waiting_on:alex"
            ])
        );

        let updated_task = TodoistTask {
            content: "Follow up today".to_string(),
            labels: vec![
                "focus".to_string(),
                "ops".to_string(),
                "review_state:needs_review".to_string(),
                "waiting_on:alex".to_string(),
            ],
            ..current
        };
        let persisted = persist_todoist_task(
            &storage,
            Some(commitment),
            &updated_task,
            connection_id,
            Some("runtime"),
            None,
            &plan.requested_by_node_id,
            true,
        )
        .await
        .unwrap();
        assert_eq!(persisted.commitment_id, commitment_id.as_ref());

        let updated = storage
            .get_commitment_by_id(commitment_id.as_ref())
            .await
            .unwrap()
            .expect("updated commitment should exist");
        assert_eq!(updated.text, "Follow up today");
        assert_eq!(updated.metadata_json["waiting_on"], "alex");
        assert_eq!(updated.metadata_json["review_state"], "needs_review");
        assert_eq!(
            updated.metadata_json["labels"],
            json!([
                "focus",
                "ops",
                "review_state:needs_review",
                "waiting_on:alex"
            ])
        );
    }

    #[test]
    fn completed_task_after_close_marks_task_done_when_follow_up_get_is_missing() {
        let current = TodoistTask {
            id: "task_1".to_string(),
            content: "Follow up".to_string(),
            labels: vec!["focus".to_string()],
            project_id: Some("todo-proj-1".to_string()),
            priority: Some(2),
            checked: Some(false),
            due: Some(TodoistDue {
                date: Some("2026-03-19".to_string()),
                datetime: None,
            }),
            deadline: None,
            updated_at: Some("2026-03-18T08:00:00Z".to_string()),
        };

        let completed = completed_task_after_close(&current, None, OffsetDateTime::UNIX_EPOCH);

        assert_eq!(completed.id, current.id);
        assert_eq!(completed.content, current.content);
        assert_eq!(completed.project_id, current.project_id);
        assert_eq!(completed.labels, current.labels);
        assert_eq!(completed.checked, Some(true));
        assert_eq!(
            completed.updated_at.as_deref(),
            Some("1970-01-01T00:00:00Z")
        );
    }
}
