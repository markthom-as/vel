use serde_json::Value as JsonValue;
use sqlx::SqlitePool;
use std::collections::HashMap;

use crate::db::StorageError;

fn parse_setting_value(key: &str, raw: &str) -> Result<JsonValue, StorageError> {
    serde_json::from_str(raw).map_err(|error| {
        StorageError::DataCorrupted(format!("setting {key} contains invalid JSON: {error}"))
    })
}

pub(crate) async fn get_all_settings(
    pool: &SqlitePool,
) -> Result<HashMap<String, JsonValue>, StorageError> {
    let rows = sqlx::query_as::<_, (String, String)>("SELECT key, value_json FROM settings")
        .fetch_all(pool)
        .await?;
    let mut out = HashMap::new();
    for (k, v) in rows {
        let val = parse_setting_value(&k, &v)?;
        out.insert(k, val);
    }
    Ok(out)
}

pub(crate) async fn get_setting(
    pool: &SqlitePool,
    key: &str,
) -> Result<Option<JsonValue>, StorageError> {
    let row = sqlx::query_as::<_, (String,)>("SELECT value_json FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    row.map(|(value_json,)| parse_setting_value(key, &value_json))
        .transpose()
}

pub(crate) async fn set_setting(
    pool: &SqlitePool,
    key: &str,
    value: &JsonValue,
) -> Result<(), StorageError> {
    let json = serde_json::to_string(value).map_err(|e| StorageError::Validation(e.to_string()))?;
    sqlx::query("INSERT INTO settings (key, value_json) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json")
        .bind(key)
        .bind(&json)
        .execute(pool)
        .await?;
    Ok(())
}

pub(crate) async fn get_secret_setting(
    pool: &SqlitePool,
    key: &str,
) -> Result<Option<JsonValue>, StorageError> {
    let row =
        sqlx::query_as::<_, (String,)>("SELECT value_json FROM secret_settings WHERE key = ?")
            .bind(key)
            .fetch_optional(pool)
            .await?;
    row.map(|(value_json,)| parse_setting_value(key, &value_json))
        .transpose()
}

pub(crate) async fn get_secret_settings_by_prefix(
    pool: &SqlitePool,
    prefix: &str,
) -> Result<HashMap<String, JsonValue>, StorageError> {
    let like_pattern = format!("{prefix}%");
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT key, value_json FROM secret_settings WHERE key LIKE ?",
    )
    .bind(like_pattern)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::new();
    for (k, v) in rows {
        let val = parse_setting_value(&k, &v)?;
        out.insert(k, val);
    }
    Ok(out)
}

pub(crate) async fn list_secret_setting_keys(
    pool: &SqlitePool,
) -> Result<Vec<String>, StorageError> {
    let rows = sqlx::query_as::<_, (String,)>("SELECT key FROM secret_settings ORDER BY key ASC")
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|(key,)| key).collect())
}

pub(crate) async fn set_secret_setting(
    pool: &SqlitePool,
    key: &str,
    value: &JsonValue,
) -> Result<(), StorageError> {
    let json = serde_json::to_string(value).map_err(|e| StorageError::Validation(e.to_string()))?;
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO secret_settings (key, value_json) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json")
        .bind(key)
        .bind(&json)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM settings WHERE key = ?")
        .bind(key)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
