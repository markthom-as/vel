use anyhow::{bail, Context};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};
use time::OffsetDateTime;

const DEFAULT_FEEDBACK_PATH: &str = "var/feedback/cli-feedback.jsonl";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackRecord {
    pub schema_version: u8,
    #[serde(with = "time::serde::rfc3339")]
    pub recorded_at: OffsetDateTime,
    pub source: String,
    pub message: String,
    pub cwd: Option<String>,
    pub command_context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FeedbackResult {
    recorded_path: String,
    upstream_status: Option<u16>,
    record: FeedbackRecord,
}

pub async fn run(
    message: String,
    command_context: Option<String>,
    output_path: Option<String>,
    endpoint: Option<String>,
    json: bool,
) -> anyhow::Result<()> {
    let record = FeedbackRecord {
        schema_version: 1,
        recorded_at: OffsetDateTime::now_utc(),
        source: "vel-cli".to_string(),
        message,
        cwd: env::current_dir()
            .ok()
            .map(|path| path.to_string_lossy().to_string()),
        command_context,
    };

    let path = feedback_path(output_path.as_deref());
    append_feedback(&path, &record)?;
    let upstream_status = post_feedback(endpoint.as_deref(), &record).await?;

    let result = FeedbackResult {
        recorded_path: path.to_string_lossy().to_string(),
        upstream_status,
        record,
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else if let Some(status) = upstream_status {
        println!(
            "feedback recorded locally and sent upstream (status: {})",
            status
        );
    } else {
        println!("feedback recorded locally: {}", result.recorded_path);
    }

    Ok(())
}

fn feedback_path(output_path: Option<&str>) -> PathBuf {
    output_path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_FEEDBACK_PATH))
}

fn append_feedback(path: &Path, record: &FeedbackRecord) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("create feedback directory {}", parent.display()))?;
    }

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("open feedback log {}", path.display()))?;
    let line = serde_json::to_string(record)?;
    writeln!(file, "{line}").with_context(|| format!("write feedback log {}", path.display()))?;
    Ok(())
}

async fn post_feedback(
    endpoint: Option<&str>,
    record: &FeedbackRecord,
) -> anyhow::Result<Option<u16>> {
    let endpoint = endpoint
        .map(str::to_string)
        .or_else(|| env::var("VEL_CLI_FEEDBACK_ENDPOINT").ok());
    let Some(endpoint) = endpoint else {
        return Ok(None);
    };

    let response = reqwest::Client::new()
        .post(&endpoint)
        .json(record)
        .send()
        .await
        .with_context(|| format!("post feedback to {endpoint}"))?;
    let status = response.status();
    if !status.is_success() {
        bail!("feedback upstream returned HTTP {}", status.as_u16());
    }
    Ok(Some(status.as_u16()))
}

#[cfg(test)]
mod tests {
    use super::{append_feedback, FeedbackRecord};
    use std::fs;
    use tempfile::tempdir;
    use time::OffsetDateTime;

    #[test]
    fn append_feedback_writes_jsonl_record() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("feedback.jsonl");
        let record = FeedbackRecord {
            schema_version: 1,
            recorded_at: OffsetDateTime::UNIX_EPOCH,
            source: "vel-cli".to_string(),
            message: "flag rejected without valid values".to_string(),
            cwd: Some("/tmp/vel".to_string()),
            command_context: Some("vel project create".to_string()),
        };

        append_feedback(&path, &record).expect("append feedback");

        let content = fs::read_to_string(path).expect("feedback log");
        let parsed: FeedbackRecord =
            serde_json::from_str(content.trim()).expect("feedback record json");
        assert_eq!(parsed.message, "flag rejected without valid values");
        assert_eq!(
            parsed.command_context.as_deref(),
            Some("vel project create")
        );
    }
}
