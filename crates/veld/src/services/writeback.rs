#![allow(dead_code)] // Writeback orchestration is kept local until the supervised writeback lane is wired through.

use serde_json::{json, Value as JsonValue};
use time::OffsetDateTime;
use vel_config::AppConfig;
use vel_core::{
    ConflictCaseKind, ConflictCaseRecord, ConflictCaseStatus, IntegrationConnectionId,
    IntegrationConnectionStatus, IntegrationFamily, IntegrationProvider, IntegrationSourceRef,
    NodeIdentity, OrderingStamp, WritebackOperationId, WritebackOperationKind,
    WritebackOperationRecord, WritebackRisk, WritebackStatus, WritebackTargetRef,
};
use vel_storage::{IntegrationConnectionFilters, IntegrationConnectionInsert, Storage};

use crate::{
    adapters::{notes, reminders},
    errors::AppError,
    services::{integrations_email, integrations_github, integrations_todoist},
};

const NOTES_PROVIDER_KEY: &str = "notes";
const REMINDERS_PROVIDER_KEY: &str = "reminders";
const TODOIST_PROVIDER_KEY: &str = "todoist";
pub(crate) const SAFE_MODE_MESSAGE: &str =
    "writeback is disabled by default (safe mode). Enable writeback in Settings before applying external mutations";

#[derive(Debug, Clone)]
pub(crate) struct NotesWriteRequest {
    pub path: String,
    pub content: String,
    pub project_id: Option<String>,
    pub notes_root_path: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ReminderWriteRequest {
    pub reminder_id: Option<String>,
    pub title: Option<String>,
    pub list_id: Option<String>,
    pub list_title: Option<String>,
    pub notes: Option<String>,
    pub due_at: Option<i64>,
    pub priority: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<JsonValue>,
}

pub async fn queue_writeback_operation(
    storage: &Storage,
    record: WritebackOperationRecord,
    ordering_stamp: OrderingStamp,
) -> Result<WritebackOperationRecord, AppError> {
    storage
        .insert_writeback_operation(&record, &ordering_stamp)
        .await
        .map_err(Into::into)
}

pub async fn mark_writeback_applied(
    storage: &Storage,
    id: &WritebackOperationId,
    result_payload: Option<JsonValue>,
    applied_at: OffsetDateTime,
) -> Result<WritebackOperationRecord, AppError> {
    let mut record = storage
        .get_writeback_operation(id.as_ref())
        .await?
        .ok_or_else(|| AppError::not_found(format!("writeback operation {} not found", id)))?;
    record.status = WritebackStatus::Applied;
    record.result_payload = result_payload;
    record.applied_at = Some(applied_at);
    record.updated_at = applied_at;
    storage.update_writeback_operation(&record).await?;
    Ok(record)
}

pub async fn mark_writeback_failed(
    storage: &Storage,
    id: &WritebackOperationId,
    result_payload: Option<JsonValue>,
    updated_at: OffsetDateTime,
) -> Result<WritebackOperationRecord, AppError> {
    let mut record = storage
        .get_writeback_operation(id.as_ref())
        .await?
        .ok_or_else(|| AppError::not_found(format!("writeback operation {} not found", id)))?;
    record.status = WritebackStatus::Failed;
    record.result_payload = result_payload;
    record.updated_at = updated_at;
    storage.update_writeback_operation(&record).await?;
    Ok(record)
}

pub async fn open_conflict_case(
    storage: &Storage,
    record: ConflictCaseRecord,
    writeback_id: Option<&WritebackOperationId>,
) -> Result<ConflictCaseRecord, AppError> {
    let record = storage.insert_conflict_case(&record).await?;
    if let Some(writeback_id) = writeback_id {
        let mut operation = storage
            .get_writeback_operation(writeback_id.as_ref())
            .await?
            .ok_or_else(|| {
                AppError::not_found(format!("writeback operation {} not found", writeback_id))
            })?;
        operation.status = WritebackStatus::Conflicted;
        operation.conflict_case_id = Some(record.id.to_string());
        operation.updated_at = record.updated_at;
        storage.update_writeback_operation(&operation).await?;
    }
    Ok(record)
}

pub async fn list_pending_writebacks(
    storage: &Storage,
    limit: u32,
) -> Result<Vec<WritebackOperationRecord>, AppError> {
    let queued = storage
        .list_writeback_operations(Some(WritebackStatus::Queued), limit)
        .await?;
    let in_progress = storage
        .list_writeback_operations(Some(WritebackStatus::InProgress), limit)
        .await?;
    let conflicted = storage
        .list_writeback_operations(Some(WritebackStatus::Conflicted), limit)
        .await?;
    let mut combined = Vec::new();
    combined.extend(queued);
    combined.extend(in_progress);
    combined.extend(conflicted);
    combined.sort_by(|left, right| {
        right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| left.id.as_ref().cmp(right.id.as_ref()))
    });
    combined.truncate(limit as usize);
    Ok(combined)
}

pub async fn list_open_conflicts(
    storage: &Storage,
    limit: u32,
) -> Result<Vec<ConflictCaseRecord>, AppError> {
    storage
        .list_open_conflict_cases(limit)
        .await
        .map_err(Into::into)
}

pub(crate) async fn open_todoist_ordering_conflicts(
    storage: &Storage,
    limit: u32,
) -> Result<Vec<ConflictCaseRecord>, AppError> {
    let queued = storage
        .list_writeback_operations_with_ordering_stamp(Some(WritebackStatus::Queued), limit)
        .await?;
    let mut conflicts = Vec::new();

    for candidate in queued {
        let operation = candidate.operation;
        if operation.target.family != IntegrationFamily::Tasks
            || operation.target.provider_key != TODOIST_PROVIDER_KEY
        {
            continue;
        }
        let Some(external_id) = operation.target.external_id.as_deref() else {
            continue;
        };
        let Some(upstream_ref) = storage
            .get_upstream_object_ref_by_external_target(
                IntegrationFamily::Tasks,
                TODOIST_PROVIDER_KEY,
                external_id,
            )
            .await?
        else {
            continue;
        };
        if upstream_ref.ordering_stamp <= candidate.ordering_stamp {
            continue;
        }

        let now = OffsetDateTime::now_utc();
        let conflict = open_conflict_case(
            storage,
            ConflictCaseRecord {
                id: vel_core::ConflictCaseId::new(),
                kind: ConflictCaseKind::UpstreamVsLocal,
                status: ConflictCaseStatus::Open,
                target: operation.target.clone(),
                summary: format!(
                    "todoist writeback {} blocked because upstream task {} has a newer ordering stamp",
                    operation.id, external_id
                ),
                local_payload: json!({
                    "writeback_id": operation.id,
                    "requested_payload": operation.requested_payload,
                    "ordering_stamp": candidate.ordering_stamp,
                }),
                upstream_payload: Some(json!({
                    "upstream_ref_id": upstream_ref.id,
                    "local_object_kind": upstream_ref.local_object_kind,
                    "local_object_id": upstream_ref.local_object_id,
                    "external_id": upstream_ref.external_id,
                    "metadata": upstream_ref.metadata_json,
                    "ordering_stamp": upstream_ref.ordering_stamp,
                })),
                resolution_payload: None,
                opened_at: now,
                resolved_at: None,
                updated_at: now,
            },
            Some(&operation.id),
        )
        .await?;
        conflicts.push(conflict);
    }

    Ok(conflicts)
}

async fn ensure_writeback_enabled(storage: &Storage, config: &AppConfig) -> Result<(), AppError> {
    if crate::services::operator_settings::runtime_writeback_enabled(storage, config).await? {
        Ok(())
    } else {
        Err(AppError::forbidden(SAFE_MODE_MESSAGE))
    }
}

pub(crate) async fn notes_create_note(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: NotesWriteRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    execute_notes_writeback(
        storage,
        config,
        requested_by_node_id,
        request,
        WritebackOperationKind::NotesCreateNote,
        false,
    )
    .await
}

pub(crate) async fn notes_append_note(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: NotesWriteRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    execute_notes_writeback(
        storage,
        config,
        requested_by_node_id,
        request,
        WritebackOperationKind::NotesAppendNote,
        true,
    )
    .await
}

pub(crate) async fn reminders_create(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: ReminderWriteRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    execute_reminder_writeback(
        storage,
        config,
        requested_by_node_id,
        WritebackOperationKind::RemindersCreate,
        request,
        reminders::ReminderWriteKind::Create,
    )
    .await
}

pub(crate) async fn reminders_update(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: ReminderWriteRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    if request.title.is_none()
        && request.list_id.is_none()
        && request.list_title.is_none()
        && request.notes.is_none()
        && request.due_at.is_none()
        && request.priority.is_none()
        && request.tags.is_none()
        && request.metadata.is_none()
    {
        return Err(AppError::bad_request(
            "reminders_update requires at least one changed field",
        ));
    }
    execute_reminder_writeback(
        storage,
        config,
        requested_by_node_id,
        WritebackOperationKind::RemindersUpdate,
        request,
        reminders::ReminderWriteKind::Update,
    )
    .await
}

pub(crate) async fn reminders_complete(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: ReminderWriteRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    execute_reminder_writeback(
        storage,
        config,
        requested_by_node_id,
        WritebackOperationKind::RemindersComplete,
        request,
        reminders::ReminderWriteKind::Complete,
    )
    .await
}

pub(crate) async fn github_create_issue(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: integrations_github::GithubCreateIssueRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    integrations_github::github_create_issue(storage, requested_by_node_id, request).await
}

pub(crate) async fn github_add_comment(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: integrations_github::GithubCommentRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    integrations_github::github_add_comment(storage, requested_by_node_id, request).await
}

pub(crate) async fn github_close_issue(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: integrations_github::GithubIssueActionRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    integrations_github::github_close_issue(storage, requested_by_node_id, request).await
}

pub(crate) async fn github_reopen_issue(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: integrations_github::GithubIssueActionRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    integrations_github::github_reopen_issue(storage, requested_by_node_id, request).await
}

pub(crate) async fn email_create_draft_reply(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: integrations_email::EmailCreateDraftReplyRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    integrations_email::email_create_draft_reply(storage, requested_by_node_id, request).await
}

pub(crate) async fn email_send_draft(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: integrations_email::EmailSendDraftRequest,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    integrations_email::email_send_draft(storage, requested_by_node_id, request).await
}

async fn execute_notes_writeback(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    request: NotesWriteRequest,
    kind: WritebackOperationKind,
    append: bool,
) -> Result<WritebackOperationRecord, AppError> {
    let requested_payload = json!({
        "path": request.path,
        "content": request.content,
        "project_id": request.project_id,
        "notes_root_path": request.notes_root_path,
        "operation": kind.to_string(),
    });
    let requested_by_node_id = normalize_requested_by_node_id(requested_by_node_id);
    let connection_id = ensure_foundation_connection(
        storage,
        IntegrationFamily::Notes,
        NOTES_PROVIDER_KEY,
        "Notes",
        IntegrationConnectionStatus::Connected,
    )
    .await?;
    let projects = storage.list_projects().await?;
    let scoped_roots = notes_roots_for_request(config, &projects, request.project_id.as_deref())?;

    match notes::write_scoped_note(
        &scoped_roots,
        &request.path,
        request.notes_root_path.as_deref(),
        &request.content,
        append,
    )
    .await
    {
        Ok(result) => {
            let target = WritebackTargetRef {
                family: IntegrationFamily::Notes,
                provider_key: NOTES_PROVIDER_KEY.to_string(),
                project_id: scoped_roots.iter().find_map(|root| root.project_id.clone()),
                connection_id: Some(connection_id.clone()),
                external_id: Some(result.absolute_path.display().to_string()),
            };
            let provenance = vec![IntegrationSourceRef {
                family: IntegrationFamily::Notes,
                provider_key: NOTES_PROVIDER_KEY.to_string(),
                connection_id,
                external_id: result.absolute_path.display().to_string(),
            }];
            insert_terminal_writeback(
                storage,
                &requested_by_node_id,
                WritebackOperationRecord {
                    id: WritebackOperationId::new(),
                    kind,
                    risk: WritebackRisk::Safe,
                    status: WritebackStatus::Applied,
                    target,
                    requested_payload,
                    result_payload: Some(json!({
                        "state": "applied",
                        "absolute_path": result.absolute_path.display().to_string(),
                        "relative_path": result.relative_path,
                        "root_path": result.root_path.display().to_string(),
                        "bytes_written": result.bytes_written,
                    })),
                    provenance,
                    conflict_case_id: None,
                    requested_by_node_id: requested_by_node_id.clone(),
                    requested_at: OffsetDateTime::now_utc(),
                    applied_at: Some(OffsetDateTime::now_utc()),
                    updated_at: OffsetDateTime::now_utc(),
                },
            )
            .await
        }
        Err(notes::ScopedNoteWriteError::Blocked(message)) => {
            let target = WritebackTargetRef {
                family: IntegrationFamily::Notes,
                provider_key: NOTES_PROVIDER_KEY.to_string(),
                project_id: scoped_roots.iter().find_map(|root| root.project_id.clone()),
                connection_id: Some(connection_id),
                external_id: Some(request.path.clone()),
            };
            insert_terminal_writeback(
                storage,
                &requested_by_node_id,
                WritebackOperationRecord {
                    id: WritebackOperationId::new(),
                    kind,
                    risk: WritebackRisk::Blocked,
                    status: WritebackStatus::Denied,
                    target,
                    requested_payload,
                    result_payload: Some(json!({
                        "state": "blocked",
                        "message": message,
                    })),
                    provenance: vec![],
                    conflict_case_id: None,
                    requested_by_node_id: requested_by_node_id.clone(),
                    requested_at: OffsetDateTime::now_utc(),
                    applied_at: None,
                    updated_at: OffsetDateTime::now_utc(),
                },
            )
            .await
        }
        Err(notes::ScopedNoteWriteError::NoAllowedRoots) => Err(AppError::bad_request(
            "notes writeback requires notes_path or project notes roots",
        )),
        Err(notes::ScopedNoteWriteError::InvalidPath(message)) => {
            Err(AppError::bad_request(message))
        }
        Err(notes::ScopedNoteWriteError::Io(message)) => Err(AppError::internal(message)),
    }
}

async fn execute_reminder_writeback(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    kind: WritebackOperationKind,
    request: ReminderWriteRequest,
    write_kind: reminders::ReminderWriteKind,
) -> Result<WritebackOperationRecord, AppError> {
    let requested_by_node_id = normalize_requested_by_node_id(requested_by_node_id);
    let reminder_id = request
        .reminder_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| {
            (write_kind == reminders::ReminderWriteKind::Create)
                .then(|| format!("rem_local_{}", uuid::Uuid::new_v4().simple()))
        });
    let connection_id = ensure_foundation_connection(
        storage,
        IntegrationFamily::Tasks,
        REMINDERS_PROVIDER_KEY,
        "Apple Reminders",
        IntegrationConnectionStatus::Connected,
    )
    .await?;
    let target = WritebackTargetRef {
        family: IntegrationFamily::Tasks,
        provider_key: REMINDERS_PROVIDER_KEY.to_string(),
        project_id: None,
        connection_id: Some(connection_id.clone()),
        external_id: reminder_id.clone(),
    };
    let requested_payload = json!({
        "reminder_id": reminder_id,
        "title": request.title,
        "list_id": request.list_id,
        "list_title": request.list_title,
        "notes": request.notes,
        "due_at": request.due_at,
        "priority": request.priority,
        "tags": request.tags,
        "metadata": request.metadata,
        "operation": kind.to_string(),
    });

    let queued = queue_writeback_operation(
        storage,
        WritebackOperationRecord {
            id: WritebackOperationId::new(),
            kind,
            risk: WritebackRisk::Safe,
            status: WritebackStatus::Queued,
            target: target.clone(),
            requested_payload: requested_payload.clone(),
            result_payload: Some(json!({"state": "queued"})),
            provenance: vec![],
            conflict_case_id: None,
            requested_by_node_id: requested_by_node_id.clone(),
            requested_at: OffsetDateTime::now_utc(),
            applied_at: None,
            updated_at: OffsetDateTime::now_utc(),
        },
        ordering_stamp_for(&requested_by_node_id),
    )
    .await?;

    // Reminder intents surface queued, applied, conflicted, and executor_unavailable states.
    let snapshot_available = config
        .reminders_snapshot_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .is_some();
    if !snapshot_available {
        let now = OffsetDateTime::now_utc();
        let conflict = open_conflict_case(
            storage,
            ConflictCaseRecord {
                id: vel_core::ConflictCaseId::new(),
                kind: ConflictCaseKind::ExecutorUnavailable,
                status: ConflictCaseStatus::Open,
                target,
                summary: "reminder intent queued because no local reminders executor is configured"
                    .to_string(),
                local_payload: requested_payload,
                upstream_payload: Some(json!({
                    "state": "executor_unavailable",
                    "executor": "local_snapshot",
                })),
                resolution_payload: None,
                opened_at: now,
                resolved_at: None,
                updated_at: now,
            },
            Some(&queued.id),
        )
        .await?;
        let mut stored = storage
            .get_writeback_operation(queued.id.as_ref())
            .await?
            .ok_or_else(|| AppError::not_found("queued reminder writeback not found"))?;
        stored.conflict_case_id = Some(conflict.id.to_string());
        return Ok(stored);
    }

    let result = reminders::apply_write_intent(
        config,
        write_kind,
        reminder_id.as_deref(),
        reminders::ReminderWriteMutation {
            title: request.title,
            list_id: request.list_id,
            list_title: request.list_title,
            notes: request.notes,
            due_at: request.due_at,
            priority: request.priority,
            tags: request.tags,
            metadata: request.metadata,
        },
    )
    .await?;
    let applied = mark_writeback_applied(
        storage,
        &queued.id,
        Some(json!({
            "state": "applied",
            "snapshot_path": result.snapshot_path,
            "reminder_id": result.reminder.reminder_id,
            "completed": result.reminder.completed,
        })),
        OffsetDateTime::now_utc(),
    )
    .await?;
    Ok(applied)
}

async fn insert_terminal_writeback(
    storage: &Storage,
    requested_by_node_id: &str,
    record: WritebackOperationRecord,
) -> Result<WritebackOperationRecord, AppError> {
    queue_writeback_operation(storage, record, ordering_stamp_for(requested_by_node_id)).await
}

fn notes_roots_for_request(
    config: &AppConfig,
    projects: &[vel_storage::ProjectRecord],
    project_id: Option<&str>,
) -> Result<Vec<notes::AllowedNotesRoot>, AppError> {
    // Allowed note writes are bounded to notes_path, project.primary_notes_root, and
    // project.secondary_notes_roots. Anything else is persisted as blocked.
    let selected_project = project_id.map(str::trim).filter(|value| !value.is_empty());
    if let Some(project_id) = selected_project {
        let project = projects
            .iter()
            .find(|project| project.id.as_ref() == project_id)
            .ok_or_else(|| AppError::not_found("project not found"))?;
        return Ok(notes::allowed_write_roots(
            &AppConfig::default(),
            std::slice::from_ref(project),
        ));
    }
    Ok(notes::allowed_write_roots(config, projects))
}

fn ordering_stamp_for(requested_by_node_id: &str) -> OrderingStamp {
    OrderingStamp::new(
        OffsetDateTime::now_utc().unix_timestamp(),
        0,
        NodeIdentity::from(normalize_requested_by_node_id(requested_by_node_id)),
    )
}

fn normalize_requested_by_node_id(node_id: &str) -> String {
    let trimmed = node_id.trim();
    if trimmed.is_empty() {
        "vel-local".to_string()
    } else {
        trimmed.to_string()
    }
}

async fn ensure_foundation_connection(
    storage: &Storage,
    family: IntegrationFamily,
    provider_key: &str,
    display_name: &str,
    status: IntegrationConnectionStatus,
) -> Result<IntegrationConnectionId, AppError> {
    let mut existing = storage
        .list_integration_connections(IntegrationConnectionFilters {
            family: Some(family),
            provider_key: Some(provider_key.to_string()),
            status: None,
            include_disabled: true,
        })
        .await?;
    if let Some(connection) = existing.pop() {
        return Ok(connection.id);
    }

    let provider = IntegrationProvider::new(family, provider_key)
        .map_err(|error| AppError::internal(format!("{provider_key} provider: {error}")))?;
    storage
        .insert_integration_connection(IntegrationConnectionInsert {
            family,
            provider,
            status,
            display_name: display_name.to_string(),
            account_ref: None,
            metadata_json: json!({ "foundation": true }),
        })
        .await
        .map_err(Into::into)
}

pub(crate) async fn todoist_create_task(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    mutation: integrations_todoist::TodoistTaskMutation,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    let plan =
        integrations_todoist::plan_todoist_create_task(storage, requested_by_node_id, mutation)
            .await?;
    execute_todoist_writeback(storage, plan, WritebackOperationKind::TodoistCreateTask).await
}

pub(crate) async fn todoist_update_task(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    commitment_id: &str,
    mutation: integrations_todoist::TodoistTaskMutation,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    let plan = integrations_todoist::plan_todoist_update_task(
        storage,
        requested_by_node_id,
        commitment_id,
        mutation,
    )
    .await?;
    execute_todoist_writeback(storage, plan, WritebackOperationKind::TodoistUpdateTask).await
}

pub(crate) async fn todoist_complete_task(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    commitment_id: &str,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    let plan = integrations_todoist::plan_todoist_complete_task(
        storage,
        requested_by_node_id,
        commitment_id,
    )
    .await?;
    execute_todoist_writeback(storage, plan, WritebackOperationKind::TodoistCompleteTask).await
}

pub(crate) async fn todoist_reopen_task(
    storage: &Storage,
    config: &AppConfig,
    requested_by_node_id: &str,
    commitment_id: &str,
) -> Result<WritebackOperationRecord, AppError> {
    ensure_writeback_enabled(storage, config).await?;
    let plan = integrations_todoist::plan_todoist_reopen_task(
        storage,
        requested_by_node_id,
        commitment_id,
    )
    .await?;
    execute_todoist_writeback(storage, plan, WritebackOperationKind::TodoistReopenTask).await
}

async fn execute_todoist_writeback(
    storage: &Storage,
    plan: integrations_todoist::TodoistWritePlan,
    kind: WritebackOperationKind,
) -> Result<WritebackOperationRecord, AppError> {
    let now = OffsetDateTime::now_utc();
    let ordering_stamp = OrderingStamp::new(
        now.unix_timestamp(),
        0,
        vel_core::NodeIdentity::from(plan.requested_by_node_id.clone()),
    );
    let queued = queue_writeback_operation(
        storage,
        WritebackOperationRecord {
            id: WritebackOperationId::new(),
            kind,
            risk: WritebackRisk::Safe,
            status: WritebackStatus::Queued,
            target: plan.target.clone(),
            requested_payload: plan.requested_payload.clone(),
            result_payload: None,
            provenance: plan.provenance.clone(),
            conflict_case_id: None,
            requested_by_node_id: plan.requested_by_node_id.clone(),
            requested_at: now,
            applied_at: None,
            updated_at: now,
        },
        ordering_stamp,
    )
    .await?;

    match integrations_todoist::execute_todoist_write_plan(storage, &plan).await? {
        integrations_todoist::TodoistWriteExecutionResult::Applied {
            result_payload,
            target_external_id,
            provenance,
        } => {
            let mut stored = storage
                .get_writeback_operation(queued.id.as_ref())
                .await?
                .ok_or_else(|| {
                    AppError::not_found(format!(
                        "writeback operation {} not found after queue",
                        queued.id
                    ))
                })?;
            stored.status = WritebackStatus::Applied;
            stored.result_payload = Some(result_payload);
            stored.applied_at = Some(OffsetDateTime::now_utc());
            stored.updated_at = stored.applied_at.unwrap_or(now);
            if let Some(external_id) = target_external_id {
                stored.target.external_id = Some(external_id);
            }
            if !provenance.is_empty() {
                stored.provenance = provenance;
            }
            storage.update_writeback_operation(&stored).await?;
            Ok(stored)
        }
        integrations_todoist::TodoistWriteExecutionResult::Conflict {
            kind,
            summary,
            upstream_payload,
        } => {
            let now = OffsetDateTime::now_utc();
            let conflict = open_conflict_case(
                storage,
                ConflictCaseRecord {
                    id: vel_core::ConflictCaseId::new(),
                    kind,
                    status: ConflictCaseStatus::Open,
                    target: plan.target,
                    summary,
                    local_payload: plan.requested_payload,
                    upstream_payload,
                    resolution_payload: None,
                    opened_at: now,
                    resolved_at: None,
                    updated_at: now,
                },
                Some(&queued.id),
            )
            .await?;
            let mut stored = storage
                .get_writeback_operation(queued.id.as_ref())
                .await?
                .ok_or_else(|| {
                    AppError::not_found(format!(
                        "writeback operation {} not found after conflict",
                        queued.id
                    ))
                })?;
            stored.conflict_case_id = Some(conflict.id.to_string());
            Ok(stored)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;
    use vel_core::{
        ConflictCaseKind, ConflictCaseStatus, IntegrationFamily, NodeIdentity,
        WritebackOperationKind, WritebackRisk, WritebackTargetRef,
    };
    use vel_storage::{Storage, UpstreamObjectRefRecord};

    fn sample_writeback(now: OffsetDateTime) -> (WritebackOperationRecord, OrderingStamp) {
        (
            WritebackOperationRecord {
                id: "wb_service_1".to_string().into(),
                kind: WritebackOperationKind::TodoistCreateTask,
                risk: WritebackRisk::Safe,
                status: WritebackStatus::Queued,
                target: WritebackTargetRef {
                    family: IntegrationFamily::Tasks,
                    provider_key: "todoist".to_string(),
                    project_id: Some("proj_service".to_string().into()),
                    connection_id: Some("icn_service".to_string().into()),
                    external_id: Some("todo_1".to_string()),
                },
                requested_payload: serde_json::json!({"content": "follow up"}),
                result_payload: None,
                provenance: vec![],
                conflict_case_id: None,
                requested_by_node_id: "node-alpha".to_string(),
                requested_at: now,
                applied_at: None,
                updated_at: now,
            },
            OrderingStamp::new(
                now.unix_timestamp(),
                1,
                NodeIdentity::from("123e4567-e89b-12d3-a456-426614174000".to_string()),
            ),
        )
    }

    #[tokio::test]
    async fn open_conflict_case_marks_writeback_conflicted() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let now = OffsetDateTime::now_utc();
        let (record, ordering_stamp) = sample_writeback(now);
        queue_writeback_operation(&storage, record.clone(), ordering_stamp)
            .await
            .unwrap();

        let conflict = ConflictCaseRecord {
            id: "conf_service_1".to_string().into(),
            kind: ConflictCaseKind::UpstreamVsLocal,
            status: ConflictCaseStatus::Open,
            target: record.target.clone(),
            summary: "upstream changed".to_string(),
            local_payload: serde_json::json!({"content": "follow up"}),
            upstream_payload: Some(serde_json::json!({"content": "other"})),
            resolution_payload: None,
            opened_at: now,
            resolved_at: None,
            updated_at: now + Duration::minutes(1),
        };

        open_conflict_case(&storage, conflict.clone(), Some(&record.id))
            .await
            .unwrap();

        let stored = storage
            .get_writeback_operation(record.id.as_ref())
            .await
            .unwrap()
            .expect("writeback should exist");
        assert_eq!(stored.status, WritebackStatus::Conflicted);
        assert_eq!(stored.conflict_case_id.as_deref(), Some("conf_service_1"));
    }

    #[tokio::test]
    async fn todoist_ordering_conflict_opens_when_upstream_stamp_wins() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let now = OffsetDateTime::now_utc();
        let record = WritebackOperationRecord {
            id: "wb_ordering_1".to_string().into(),
            kind: WritebackOperationKind::TodoistUpdateTask,
            risk: WritebackRisk::Safe,
            status: WritebackStatus::Queued,
            target: WritebackTargetRef {
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: Some("proj_service".to_string().into()),
                connection_id: Some("icn_service".to_string().into()),
                external_id: Some("todo_1".to_string()),
            },
            requested_payload: serde_json::json!({"content": "local edit"}),
            result_payload: None,
            provenance: vec![],
            conflict_case_id: None,
            requested_by_node_id: "node-alpha".to_string(),
            requested_at: now,
            applied_at: None,
            updated_at: now,
        };
        queue_writeback_operation(
            &storage,
            record.clone(),
            OrderingStamp::new(100, 1, NodeIdentity::from("node-alpha")),
        )
        .await
        .unwrap();
        storage
            .upsert_upstream_object_ref(&UpstreamObjectRefRecord {
                id: "uor_todoist_cmt_1".to_string(),
                family: IntegrationFamily::Tasks,
                provider_key: TODOIST_PROVIDER_KEY.to_string(),
                project_id: Some("proj_service".to_string().into()),
                local_object_kind: "commitment".to_string(),
                local_object_id: "cmt_1".to_string(),
                external_id: "todo_1".to_string(),
                external_parent_id: Some("todo_proj".to_string()),
                ordering_stamp: OrderingStamp::new(101, 0, NodeIdentity::from("todoist-sync")),
                last_seen_at: now + Duration::minutes(1),
                metadata_json: serde_json::json!({"content": "upstream edit"}),
            })
            .await
            .unwrap();

        let conflicts = open_todoist_ordering_conflicts(&storage, 16).await.unwrap();

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].kind, ConflictCaseKind::UpstreamVsLocal);
        assert_eq!(conflicts[0].target.external_id.as_deref(), Some("todo_1"));
        assert_eq!(
            conflicts[0].local_payload["ordering_stamp"]["physical_ts"],
            100
        );
        assert_eq!(
            conflicts[0].upstream_payload.as_ref().unwrap()["ordering_stamp"]["physical_ts"],
            101
        );
        let stored = storage
            .get_writeback_operation(record.id.as_ref())
            .await
            .unwrap()
            .expect("writeback should still exist");
        assert_eq!(stored.status, WritebackStatus::Conflicted);
        assert_eq!(
            stored.conflict_case_id.as_deref(),
            Some(conflicts[0].id.as_ref())
        );
    }

    #[tokio::test]
    async fn notes_writeback_is_forbidden_when_safe_mode_is_default() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let error = notes_create_note(
            &storage,
            &AppConfig::default(),
            "vel-local",
            NotesWriteRequest {
                path: "daily/today.md".to_string(),
                content: "hello".to_string(),
                project_id: None,
                notes_root_path: None,
            },
        )
        .await
        .expect_err("safe mode should block notes writeback");

        assert!(error
            .to_string()
            .contains("writeback is disabled by default (safe mode)"));
        assert!(storage
            .list_writeback_operations(None, 16)
            .await
            .unwrap()
            .is_empty());
    }

    #[tokio::test]
    async fn reminders_writeback_queues_executor_unavailable_without_snapshot() {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let config = AppConfig {
            writeback_enabled: true,
            reminders_snapshot_path: None,
            ..Default::default()
        };

        let writeback = reminders_create(
            &storage,
            &config,
            "vel-local",
            ReminderWriteRequest {
                reminder_id: None,
                title: Some("Follow up with accountant".to_string()),
                list_id: Some("inbox".to_string()),
                list_title: Some("Inbox".to_string()),
                notes: None,
                due_at: None,
                priority: None,
                tags: None,
                metadata: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(writeback.kind, WritebackOperationKind::RemindersCreate);
        assert_eq!(writeback.status, WritebackStatus::Conflicted);
        assert_eq!(writeback.target.provider_key, REMINDERS_PROVIDER_KEY);
        assert!(writeback.target.external_id.is_some());
        let conflict_id = writeback
            .conflict_case_id
            .as_deref()
            .expect("executor unavailable conflict id");
        let conflict = storage
            .get_conflict_case(conflict_id)
            .await
            .unwrap()
            .expect("executor unavailable conflict");
        assert_eq!(conflict.kind, ConflictCaseKind::ExecutorUnavailable);
        assert_eq!(conflict.status, ConflictCaseStatus::Open);
        assert_eq!(
            conflict.summary,
            "reminder intent queued because no local reminders executor is configured"
        );
        assert_eq!(
            conflict.upstream_payload.as_ref().unwrap()["executor"],
            "local_snapshot"
        );
    }
}
