use serde_json::Value as JsonValue;
use sqlx::{Row, Sqlite, SqlitePool, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;
use vel_core::{CanonicalScheduleRules, Commitment, CommitmentId, CommitmentStatus};

use crate::db::{CommitmentInsert, StorageError};
use crate::mapping::timestamp_to_datetime;

pub(crate) async fn insert_commitment(
    pool: &SqlitePool,
    input: CommitmentInsert,
) -> Result<CommitmentId, StorageError> {
    let mut tx = pool.begin().await?;
    let id = insert_commitment_in_tx(&mut tx, &input).await?;
    tx.commit().await?;
    Ok(id)
}

pub(crate) async fn insert_commitment_in_tx(
    tx: &mut Transaction<'_, Sqlite>,
    input: &CommitmentInsert,
) -> Result<CommitmentId, StorageError> {
    let id = CommitmentId::new();
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let normalized_metadata = normalized_commitment_metadata(
        &input.text,
        input.due_at,
        input
            .metadata_json
            .as_ref()
            .unwrap_or(&serde_json::json!({})),
    );
    let metadata_str = serde_json::to_string(&normalized_metadata)
        .map_err(|e| StorageError::Validation(e.to_string()))?;
    let due_ts = input.due_at.map(|t| t.unix_timestamp());

    sqlx::query(
        r#"
        INSERT INTO commitments (id, text, source_type, source_id, status, due_at, project, commitment_kind, created_at, resolved_at, metadata_json)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, ?)
        "#,
    )
    .bind(id.as_ref())
    .bind(&input.text)
    .bind(&input.source_type)
    .bind(&input.source_id)
    .bind(input.status.to_string())
    .bind(due_ts)
    .bind(&input.project)
    .bind(&input.commitment_kind)
    .bind(now)
    .bind(&metadata_str)
    .execute(&mut **tx)
    .await?;

    Ok(id)
}

pub(crate) async fn get_commitment_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<Commitment>, StorageError> {
    get_commitment_by_id_with_executor(pool, id).await
}

async fn get_commitment_by_id_with_executor<'e, E>(
    executor: E,
    id: &str,
) -> Result<Option<Commitment>, StorageError>
where
    E: sqlx::Executor<'e, Database = Sqlite>,
{
    let row = sqlx::query(
        r#"SELECT id, text, source_type, source_id, status, due_at, project, commitment_kind, created_at, resolved_at, metadata_json FROM commitments WHERE id = ?"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await?;

    match row {
        Some(row) => Ok(Some(map_commitment_row(&row)?)),
        None => Ok(None),
    }
}

pub(crate) async fn list_commitments(
    pool: &SqlitePool,
    status_filter: Option<CommitmentStatus>,
    project: Option<&str>,
    kind: Option<&str>,
    limit: u32,
) -> Result<Vec<Commitment>, StorageError> {
    let limit = limit.min(200) as i64;
    let status_str = status_filter.map(|s| s.to_string());

    let rows = sqlx::query(
        r#"
        SELECT id, text, source_type, source_id, status, due_at, project, commitment_kind, created_at, resolved_at, metadata_json
        FROM commitments
        WHERE (? IS NULL OR status = ?)
          AND (? IS NULL OR project = ?)
          AND (? IS NULL OR commitment_kind = ?)
        ORDER BY created_at DESC
        LIMIT ?
        "#,
    )
    .bind(&status_str)
    .bind(&status_str)
    .bind(project)
    .bind(project)
    .bind(kind)
    .bind(kind)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| map_commitment_row(&row))
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn update_commitment(
    pool: &SqlitePool,
    id: &str,
    text: Option<&str>,
    status: Option<CommitmentStatus>,
    due_at: Option<Option<OffsetDateTime>>,
    project: Option<&str>,
    commitment_kind: Option<&str>,
    metadata_json: Option<&JsonValue>,
) -> Result<(), StorageError> {
    let mut tx = pool.begin().await?;
    update_commitment_in_tx(
        &mut tx,
        id,
        text,
        status,
        due_at,
        project,
        commitment_kind,
        metadata_json,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn update_commitment_in_tx(
    tx: &mut Transaction<'_, Sqlite>,
    id: &str,
    text: Option<&str>,
    status: Option<CommitmentStatus>,
    due_at: Option<Option<OffsetDateTime>>,
    project: Option<&str>,
    commitment_kind: Option<&str>,
    metadata_json: Option<&JsonValue>,
) -> Result<(), StorageError> {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let resolved = status.and_then(|s| {
        (s == CommitmentStatus::Done || s == CommitmentStatus::Cancelled).then_some(now)
    });
    let current = get_commitment_by_id_with_executor(&mut **tx, id).await?;
    let Some(c) = current else {
        return Err(StorageError::Validation("commitment not found".to_string()));
    };

    let new_text = text.map(String::from).unwrap_or(c.text);
    let new_status = status.unwrap_or(c.status);
    let new_due = due_at.unwrap_or(c.due_at).map(|t| t.unix_timestamp());
    let new_project = project.map(String::from).or(c.project);
    let new_kind = commitment_kind.map(String::from).or(c.commitment_kind);
    let new_resolved = match status {
        Some(CommitmentStatus::Open) => None,
        Some(_) => resolved,
        None => c.resolved_at.map(|t| t.unix_timestamp()),
    };
    let normalized_due_at = new_due.and_then(|timestamp| timestamp_to_datetime(timestamp).ok());
    let normalized_metadata = metadata_json
        .map(|value| normalized_commitment_metadata(&new_text, normalized_due_at, value))
        .unwrap_or_else(|| {
            normalized_commitment_metadata(&new_text, normalized_due_at, &c.metadata_json)
        });
    let meta = serde_json::to_string(&normalized_metadata)
        .map_err(|error| StorageError::Validation(error.to_string()))?;

    sqlx::query(
        r#"
        UPDATE commitments SET text = ?, status = ?, due_at = ?, project = ?, commitment_kind = ?, resolved_at = ?, metadata_json = ?
        WHERE id = ?
        "#,
    )
    .bind(&new_text)
    .bind(new_status.to_string())
    .bind(new_due)
    .bind(&new_project)
    .bind(&new_kind)
    .bind(new_resolved)
    .bind(&meta)
    .bind(id)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub(crate) async fn set_commitment_project(
    pool: &SqlitePool,
    id: &str,
    project: Option<&str>,
) -> Result<(), StorageError> {
    sqlx::query(
        r#"
        UPDATE commitments
        SET project = ?
        WHERE id = ?
        "#,
    )
    .bind(project)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

pub(crate) async fn insert_commitment_dependency(
    pool: &SqlitePool,
    parent_commitment_id: &str,
    child_commitment_id: &str,
    dependency_type: &str,
) -> Result<String, StorageError> {
    let existing = sqlx::query_as::<_, (String,)>(
        r#"SELECT id FROM commitment_dependencies WHERE parent_commitment_id = ? AND child_commitment_id = ? AND dependency_type = ?"#,
    )
    .bind(parent_commitment_id)
    .bind(child_commitment_id)
    .bind(dependency_type)
    .fetch_optional(pool)
    .await?;

    if let Some((id,)) = existing {
        return Ok(id);
    }

    let id = format!("cdep_{}", Uuid::new_v4().simple());
    let now = OffsetDateTime::now_utc().unix_timestamp();
    sqlx::query(
        r#"INSERT INTO commitment_dependencies (id, parent_commitment_id, child_commitment_id, dependency_type, created_at) VALUES (?, ?, ?, ?, ?)"#,
    )
    .bind(&id)
    .bind(parent_commitment_id)
    .bind(child_commitment_id)
    .bind(dependency_type)
    .bind(now)
    .execute(pool)
    .await?;

    Ok(id)
}

pub(crate) async fn list_commitment_dependencies_by_parent(
    pool: &SqlitePool,
    parent_commitment_id: &str,
) -> Result<Vec<(String, String, String, i64)>, StorageError> {
    let rows = sqlx::query_as::<_, (String, String, String, i64)>(
        r#"SELECT id, child_commitment_id, dependency_type, created_at FROM commitment_dependencies WHERE parent_commitment_id = ? ORDER BY created_at ASC"#,
    )
    .bind(parent_commitment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn list_commitment_dependencies_by_child(
    pool: &SqlitePool,
    child_commitment_id: &str,
) -> Result<Vec<(String, String, String, i64)>, StorageError> {
    let rows = sqlx::query_as::<_, (String, String, String, i64)>(
        r#"SELECT id, parent_commitment_id, dependency_type, created_at FROM commitment_dependencies WHERE child_commitment_id = ? ORDER BY created_at ASC"#,
    )
    .bind(child_commitment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

fn map_commitment_row(row: &sqlx::sqlite::SqliteRow) -> Result<Commitment, StorageError> {
    let id: String = row.try_get("id")?;
    let status: String = row.try_get("status")?;
    let created_at: i64 = row.try_get("created_at")?;
    let metadata_str: String = row.try_get("metadata_json")?;
    let metadata_json = serde_json::from_str(&metadata_str).map_err(|error| {
        StorageError::DataCorrupted(format!("commitment {id} metadata_json invalid: {error}"))
    })?;
    Ok(Commitment {
        id: CommitmentId::from(id),
        text: row.try_get("text")?,
        source_type: row.try_get("source_type")?,
        source_id: row.try_get("source_id")?,
        status: status
            .parse()
            .map_err(|e: vel_core::VelCoreError| StorageError::Validation(e.to_string()))?,
        due_at: row
            .try_get::<Option<i64>, _>("due_at")?
            .and_then(|t| timestamp_to_datetime(t).ok()),
        project: row.try_get("project")?,
        commitment_kind: row.try_get("commitment_kind")?,
        created_at: timestamp_to_datetime(created_at)?,
        resolved_at: row
            .try_get::<Option<i64>, _>("resolved_at")?
            .and_then(|t| timestamp_to_datetime(t).ok()),
        metadata_json,
    })
}

fn normalized_commitment_metadata(
    text: &str,
    due_at: Option<OffsetDateTime>,
    metadata: &JsonValue,
) -> JsonValue {
    let mut normalized = metadata.clone();
    let rules = CanonicalScheduleRules::from_commitment_parts(text, metadata, due_at);
    rules.write_into_metadata(&mut normalized);
    normalized
}

#[cfg(test)]
mod tests {
    use crate::db::{CommitmentInsert, Storage, StorageError};
    use serde_json::json;
    use time::OffsetDateTime;
    use vel_core::CommitmentStatus;

    async fn test_storage() -> Storage {
        let storage = Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        storage
    }

    #[tokio::test]
    async fn insert_commitment_persists_normalized_scheduler_rules() {
        let storage = test_storage().await;
        let id = storage
            .insert_commitment(CommitmentInsert {
                text: "Deep work @30m".to_string(),
                source_type: "todoist".to_string(),
                source_id: "task_1".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("atlas".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({
                    "labels": ["block:focus", "@cal:free", "time:prenoon", "@urgent"]
                })),
            })
            .await
            .unwrap();

        let stored = storage
            .get_commitment_by_id(id.as_ref())
            .await
            .unwrap()
            .expect("stored commitment");

        assert_eq!(
            stored.metadata_json["scheduler_rules"]["block_target"],
            "focus"
        );
        assert_eq!(
            stored.metadata_json["scheduler_rules"]["duration_minutes"],
            30
        );
        assert_eq!(
            stored.metadata_json["scheduler_rules"]["time_window"],
            "prenoon"
        );
        assert_eq!(
            stored.scheduler_rules().block_target.as_deref(),
            Some("focus")
        );
    }

    #[tokio::test]
    async fn update_commitment_refreshes_normalized_scheduler_rules() {
        let storage = test_storage().await;
        let id = storage
            .insert_commitment(CommitmentInsert {
                text: "Write proposal".to_string(),
                source_type: "todoist".to_string(),
                source_id: "task_2".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: Some("atlas".to_string()),
                commitment_kind: Some("todo".to_string()),
                metadata_json: Some(json!({
                    "labels": ["defer"]
                })),
            })
            .await
            .unwrap();

        storage
            .update_commitment(
                id.as_ref(),
                Some("Write proposal @1h"),
                None,
                Some(Some(
                    OffsetDateTime::from_unix_timestamp(1_700_000_123).unwrap(),
                )),
                None,
                None,
                Some(&json!({
                    "labels": ["block:admin", "time:afternoon"]
                })),
            )
            .await
            .unwrap();

        let stored = storage
            .get_commitment_by_id(id.as_ref())
            .await
            .unwrap()
            .expect("updated commitment");

        assert_eq!(
            stored.metadata_json["scheduler_rules"]["duration_minutes"],
            60
        );
        assert_eq!(
            stored.metadata_json["scheduler_rules"]["block_target"],
            "admin"
        );
        assert_eq!(
            stored.metadata_json["scheduler_rules"]["time_window"],
            "afternoon"
        );
        assert_eq!(stored.metadata_json["scheduler_rules"]["fixed_start"], true);
    }

    #[tokio::test]
    async fn invalid_commitment_metadata_surfaces_data_corruption() {
        let storage = test_storage().await;
        let id = storage
            .insert_commitment(CommitmentInsert {
                text: "Write repair plan".to_string(),
                source_type: "manual".to_string(),
                source_id: "corrupt-metadata-test".to_string(),
                status: CommitmentStatus::Open,
                due_at: None,
                project: None,
                commitment_kind: None,
                metadata_json: Some(json!({"origin":"test"})),
            })
            .await
            .unwrap();

        sqlx::query("UPDATE commitments SET metadata_json = '{' WHERE id = ?")
            .bind(id.as_ref())
            .execute(storage.sql_pool())
            .await
            .unwrap();

        let error = storage
            .get_commitment_by_id(id.as_ref())
            .await
            .expect_err("invalid metadata should not be replaced with an empty object");

        assert!(matches!(
            error,
            StorageError::DataCorrupted(message)
                if message.contains("commitment")
                    && message.contains("metadata_json")
        ));
    }
}
