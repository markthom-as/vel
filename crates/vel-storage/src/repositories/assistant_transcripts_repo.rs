use sqlx::{Row, Sqlite, SqlitePool, Transaction};
use time::OffsetDateTime;

use crate::db::{AssistantTranscriptInsert, AssistantTranscriptRecord, StorageError};
use crate::repositories::semantic_memory_repo;

pub(crate) async fn insert_assistant_transcript(
    pool: &SqlitePool,
    input: AssistantTranscriptInsert,
) -> Result<bool, StorageError> {
    let mut tx = pool.begin().await?;
    let inserted = insert_assistant_transcript_in_tx(&mut tx, &input).await?;
    tx.commit().await?;
    Ok(inserted)
}

pub(crate) async fn insert_assistant_transcript_in_tx(
    tx: &mut Transaction<'_, Sqlite>,
    input: &AssistantTranscriptInsert,
) -> Result<bool, StorageError> {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let metadata_str = serde_json::to_string(&input.metadata_json)
        .map_err(|error| StorageError::Validation(error.to_string()))?;
    let result = sqlx::query(
        r#"INSERT OR IGNORE INTO assistant_transcripts
               (id, source, conversation_id, message_id, timestamp, role, content, metadata_json, created_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(&input.id)
    .bind(&input.source)
    .bind(&input.conversation_id)
    .bind(&input.message_id)
    .bind(input.timestamp)
    .bind(&input.role)
    .bind(&input.content)
    .bind(&metadata_str)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    if result.rows_affected() > 0 {
        semantic_memory_repo::upsert_transcript_note_record_in_tx(tx, input).await?;
    }
    Ok(result.rows_affected() > 0)
}

pub(crate) async fn list_assistant_transcripts_by_conversation(
    pool: &SqlitePool,
    conversation_id: &str,
) -> Result<Vec<AssistantTranscriptRecord>, StorageError> {
    let rows = sqlx::query(
        r#"SELECT id, source, conversation_id, message_id, timestamp, role, content, metadata_json, created_at
               FROM assistant_transcripts
               WHERE conversation_id = ?
               ORDER BY timestamp ASC, created_at ASC"#,
    )
    .bind(conversation_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter().map(map_transcript_row).collect()
}

fn map_transcript_row(
    row: sqlx::sqlite::SqliteRow,
) -> Result<AssistantTranscriptRecord, StorageError> {
    let id: String = row.try_get("id")?;
    let metadata_str: String = row.try_get("metadata_json")?;
    let metadata_json = serde_json::from_str(&metadata_str).map_err(|error| {
        StorageError::DataCorrupted(format!(
            "assistant transcript {id} metadata_json invalid: {error}"
        ))
    })?;
    Ok(AssistantTranscriptRecord {
        id,
        source: row.try_get("source")?,
        conversation_id: row.try_get("conversation_id")?,
        message_id: row.try_get("message_id")?,
        timestamp: row.try_get("timestamp")?,
        role: row.try_get("role")?,
        content: row.try_get("content")?,
        metadata_json,
        created_at: row.try_get("created_at")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        MIGRATOR.run(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn invalid_assistant_transcript_metadata_surfaces_data_corruption() {
        let pool = test_pool().await;
        insert_assistant_transcript(
            &pool,
            AssistantTranscriptInsert {
                id: "tr_test_1".to_string(),
                source: "codex".to_string(),
                conversation_id: "conv_test_1".to_string(),
                message_id: Some("msg_test_1".to_string()),
                timestamp: 1_700_000_000,
                role: "assistant".to_string(),
                content: "noted".to_string(),
                metadata_json: json!({"origin":"test"}),
            },
        )
        .await
        .unwrap();

        sqlx::query("UPDATE assistant_transcripts SET metadata_json = '{' WHERE id = ?")
            .bind("tr_test_1")
            .execute(&pool)
            .await
            .unwrap();

        let error = list_assistant_transcripts_by_conversation(&pool, "conv_test_1")
            .await
            .expect_err("invalid metadata should not be replaced with an empty object");

        assert!(matches!(
            error,
            StorageError::DataCorrupted(message)
                if message.contains("assistant transcript")
                    && message.contains("metadata_json")
        ));
    }
}
