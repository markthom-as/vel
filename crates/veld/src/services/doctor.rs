//! Doctor service: runs diagnostic checks and returns structured result.

use std::path::Path;
use vel_api_types::{
    BackupFreshnessData, BackupFreshnessStateData, BackupStatusData, BackupStatusStateData,
    BackupTrustData, BackupTrustLevelData,
};
use vel_config::load_repo_contracts_manifest;

use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoctorCheckStatus {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
pub struct DoctorCheck {
    pub name: String,
    pub status: DoctorCheckStatus,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
    pub backup: BackupTrustData,
    pub schema_version: u32,
    pub version: String,
}

pub async fn run_diagnostics(state: &AppState) -> DoctorReport {
    let mut checks = Vec::new();

    checks.push(DoctorCheck {
        name: "daemon".to_string(),
        status: DoctorCheckStatus::Ok,
        message: "ok (in-process; not probing remote)".to_string(),
    });

    let db_status = match state.storage.healthcheck().await {
        Ok(()) => DoctorCheck {
            name: "db".to_string(),
            status: DoctorCheckStatus::Ok,
            message: "ok".to_string(),
        },
        Err(e) => DoctorCheck {
            name: "db".to_string(),
            status: DoctorCheckStatus::Fail,
            message: format!("{}", e),
        },
    };
    checks.push(db_status);

    let schema_version = state.storage.schema_version().await.unwrap_or(0);
    checks.push(DoctorCheck {
        name: "schema".to_string(),
        status: DoctorCheckStatus::Ok,
        message: schema_version.to_string(),
    });

    let artifact_check = check_artifact_dir(&state.config.artifact_root);
    checks.push(artifact_check);
    checks.push(check_contracts_manifest());
    checks.push(semantic_index_profile_check(
        state
            .storage
            .semantic_index_profile_counts()
            .await
            .unwrap_or_default()
            .as_slice(),
    ));
    checks.push(semantic_source_counts_check(
        state
            .storage
            .semantic_source_kind_counts()
            .await
            .unwrap_or_default()
            .as_slice(),
    ));
    checks.push(semantic_processing_jobs_check(
        state
            .storage
            .processing_job_status_counts()
            .await
            .unwrap_or_default()
            .as_slice(),
    ));
    let backup = backup_trust(state)
        .await
        .unwrap_or_else(backup_trust_from_error);
    checks.push(backup_check(&backup));

    DoctorReport {
        checks,
        backup,
        schema_version,
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

pub(crate) async fn backup_trust(
    state: &AppState,
) -> Result<BackupTrustData, crate::errors::AppError> {
    crate::services::backup::backup_trust_for_storage(&state.storage).await
}

fn check_artifact_dir(root: &str) -> DoctorCheck {
    if root.is_empty() {
        return DoctorCheck {
            name: "artifact_dir".to_string(),
            status: DoctorCheckStatus::Fail,
            message: "missing (empty path)".to_string(),
        };
    }
    let path = Path::new(root);
    if !path.exists() {
        return match std::fs::create_dir_all(path) {
            Ok(()) => DoctorCheck {
                name: "artifact_dir".to_string(),
                status: DoctorCheckStatus::Ok,
                message: "ok (created)".to_string(),
            },
            Err(e) => DoctorCheck {
                name: "artifact_dir".to_string(),
                status: DoctorCheckStatus::Fail,
                message: format!("cannot create: {}", e),
            },
        };
    }
    if !path.is_dir() {
        return DoctorCheck {
            name: "artifact_dir".to_string(),
            status: DoctorCheckStatus::Fail,
            message: "not a directory".to_string(),
        };
    }
    let test_file = path.join(".vel_write_test");
    match std::fs::write(&test_file, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(test_file);
            DoctorCheck {
                name: "artifact_dir".to_string(),
                status: DoctorCheckStatus::Ok,
                message: "ok".to_string(),
            }
        }
        Err(e) => DoctorCheck {
            name: "artifact_dir".to_string(),
            status: DoctorCheckStatus::Fail,
            message: format!("not writable: {}", e),
        },
    }
}

fn check_contracts_manifest() -> DoctorCheck {
    match load_repo_contracts_manifest() {
        Ok(manifest) => DoctorCheck {
            name: "contracts_manifest".to_string(),
            status: DoctorCheckStatus::Ok,
            message: format!(
                "ok (version {}; live={}, templates={}, examples={}, schemas={})",
                manifest.version,
                manifest.live_configs.len(),
                manifest.templates.len(),
                manifest.contract_examples.len(),
                manifest.schema_count()
            ),
        },
        Err(error) => DoctorCheck {
            name: "contracts_manifest".to_string(),
            status: DoctorCheckStatus::Fail,
            message: format!("cannot load published contracts manifest: {error}"),
        },
    }
}

fn backup_check(backup: &BackupTrustData) -> DoctorCheck {
    let status = match backup.level {
        BackupTrustLevelData::Ok => DoctorCheckStatus::Ok,
        BackupTrustLevelData::Warn => DoctorCheckStatus::Warn,
        BackupTrustLevelData::Fail => DoctorCheckStatus::Fail,
    };
    let message = if let Some(last_backup_at) = backup.status.last_backup_at {
        format!(
            "{}; last backup at {}; warnings={}; next={}",
            backup_status_label(backup.level),
            last_backup_at,
            backup.status.warnings.len(),
            backup
                .guidance
                .first()
                .map(String::as_str)
                .unwrap_or("inspect backup posture")
        )
    } else {
        format!(
            "{}; no successful backup recorded; next={}",
            backup_status_label(backup.level),
            backup
                .guidance
                .first()
                .map(String::as_str)
                .unwrap_or("inspect backup posture")
        )
    };

    DoctorCheck {
        name: "backup".to_string(),
        status,
        message,
    }
}

fn semantic_index_profile_check(
    profiles: &[vel_storage::SemanticIndexProfileCount],
) -> DoctorCheck {
    if profiles.is_empty() {
        return DoctorCheck {
            name: "semantic_index_profiles".to_string(),
            status: DoctorCheckStatus::Ok,
            message: "ok (no indexed semantic records)".to_string(),
        };
    }

    let summary = profiles
        .iter()
        .map(|profile| {
            format!(
                "{}@{}={}",
                profile.embedding_model, profile.embedding_revision, profile.record_count
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let status = if profiles.len() == 1 {
        DoctorCheckStatus::Ok
    } else {
        DoctorCheckStatus::Warn
    };
    let prefix = if profiles.len() == 1 {
        "ok"
    } else {
        "mixed semantic index profiles"
    };

    DoctorCheck {
        name: "semantic_index_profiles".to_string(),
        status,
        message: format!("{prefix} ({summary})"),
    }
}

fn semantic_source_counts_check(counts: &[vel_storage::SemanticSourceKindCount]) -> DoctorCheck {
    if counts.is_empty() {
        return DoctorCheck {
            name: "semantic_source_counts".to_string(),
            status: DoctorCheckStatus::Ok,
            message: "ok (no indexed semantic records)".to_string(),
        };
    }

    let total = counts.iter().map(|count| count.record_count).sum::<u64>();
    let summary = counts
        .iter()
        .map(|count| format!("{}={}", count.source_kind, count.record_count))
        .collect::<Vec<_>>()
        .join(", ");

    DoctorCheck {
        name: "semantic_source_counts".to_string(),
        status: DoctorCheckStatus::Ok,
        message: format!("ok (total={total}; {summary})"),
    }
}

fn semantic_processing_jobs_check(counts: &[vel_storage::ProcessingJobStatusCount]) -> DoctorCheck {
    let capture_counts = counts
        .iter()
        .filter(|count| count.job_type == "capture_ingest")
        .collect::<Vec<_>>();

    if capture_counts.is_empty() {
        return DoctorCheck {
            name: "semantic_processing_jobs".to_string(),
            status: DoctorCheckStatus::Ok,
            message: "ok (no capture ingest jobs recorded)".to_string(),
        };
    }

    let failed_count = capture_counts
        .iter()
        .filter(|count| count.status == "failed")
        .map(|count| count.job_count)
        .sum::<i64>();
    let status = if failed_count > 0 {
        DoctorCheckStatus::Warn
    } else {
        DoctorCheckStatus::Ok
    };
    let summary = capture_counts
        .iter()
        .map(|count| format!("{}={}", count.status, count.job_count))
        .collect::<Vec<_>>()
        .join(", ");
    let prefix = if failed_count > 0 {
        "failed capture ingest jobs"
    } else {
        "ok"
    };

    DoctorCheck {
        name: "semantic_processing_jobs".to_string(),
        status,
        message: format!("{prefix} ({summary})"),
    }
}

fn backup_status_label(level: BackupTrustLevelData) -> &'static str {
    match level {
        BackupTrustLevelData::Ok => "backup ready",
        BackupTrustLevelData::Warn => "backup stale",
        BackupTrustLevelData::Fail => "backup missing",
    }
}

fn backup_trust_from_error(error: crate::errors::AppError) -> BackupTrustData {
    BackupTrustData {
        level: BackupTrustLevelData::Fail,
        status: BackupStatusData {
            state: BackupStatusStateData::Degraded,
            last_backup_id: None,
            last_backup_at: None,
            output_root: None,
            artifact_coverage: None,
            config_coverage: None,
            verification_summary: None,
            warnings: vec![format!("backup status unavailable: {error}")],
        },
        freshness: BackupFreshnessData {
            state: BackupFreshnessStateData::Missing,
            age_seconds: None,
            stale_after_seconds: crate::services::backup::BACKUP_STALE_AFTER_SECONDS,
        },
        guidance: crate::services::backup::backup_guidance(BackupTrustLevelData::Fail),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::{fs, path::PathBuf};

    use serde_json::json;
    use time::{Duration, OffsetDateTime};
    use tokio::sync::broadcast;
    use vel_config::AppConfig;
    use vel_storage::Storage;

    use crate::{policy_config::PolicyConfig, state::AppState};

    fn unique_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "vel_doctor_backup_{}_{}",
            label,
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&path).expect("temp dir should be created");
        path
    }

    async fn test_state() -> AppState {
        let db_path = unique_dir("db").join("vel.sqlite");
        let artifact_root = unique_dir("artifacts");
        let storage = Storage::connect(db_path.to_string_lossy().as_ref())
            .await
            .expect("storage");
        storage.migrate().await.expect("migrations");
        let (broadcast_tx, _) = broadcast::channel(8);

        AppState::new(
            storage,
            AppConfig {
                db_path: db_path.to_string_lossy().to_string(),
                artifact_root: artifact_root.to_string_lossy().to_string(),
                ..Default::default()
            },
            PolicyConfig::default(),
            broadcast_tx,
            None,
            None,
        )
    }

    fn manifest_json(output_root: &str, verified: bool) -> serde_json::Value {
        json!({
            "backup_id": "bkp_test",
            "created_at": "2026-03-19T09:00:00Z",
            "output_root": output_root,
            "database_snapshot_path": format!("{output_root}/data/vel.sqlite"),
            "artifact_coverage": {
                "included": ["artifacts/captures"],
                "omitted": ["artifacts/cache"],
                "notes": []
            },
            "config_coverage": {
                "included": ["config/public-settings.json"],
                "omitted": ["integration_google_calendar_secrets"],
                "notes": []
            },
            "explicit_omissions": ["integration_google_calendar_secrets"],
            "secret_omission_flags": {
                "settings_secrets_omitted": true,
                "integration_tokens_omitted": true,
                "local_key_material_omitted": true,
                "notes": []
            },
            "verification_summary": {
                "verified": verified,
                "checksum_algorithm": "sha256",
                "checksum": "abc123",
                "checked_paths": [format!("{output_root}/manifest.json")],
                "notes": []
            }
        })
    }

    #[tokio::test]
    async fn doctor_reports_warn_for_stale_verified_backup() {
        let state = test_state().await;
        let started_at = OffsetDateTime::now_utc() - Duration::hours(72);
        let output_root = unique_dir("stale-backup");

        state
            .storage
            .persist_backup_run(
                "bkp_test",
                output_root.to_string_lossy().as_ref(),
                "verified",
                &manifest_json(output_root.to_string_lossy().as_ref(), true),
                started_at,
                Some(started_at),
                Some(started_at),
                None,
            )
            .await
            .expect("backup run");

        let report = run_diagnostics(&state).await;
        let backup_check = report
            .checks
            .iter()
            .find(|check| check.name == "backup")
            .expect("backup check should be present");

        assert_eq!(backup_check.status, DoctorCheckStatus::Warn);
        assert_eq!(
            report.backup.level,
            vel_api_types::BackupTrustLevelData::Warn
        );
        assert_eq!(
            report.backup.status.state,
            vel_api_types::BackupStatusStateData::Stale
        );
    }

    #[tokio::test]
    async fn doctor_reports_fail_when_backup_history_is_missing() {
        let state = test_state().await;

        let report = run_diagnostics(&state).await;
        let backup_check = report
            .checks
            .iter()
            .find(|check| check.name == "backup")
            .expect("backup check should be present");

        assert_eq!(backup_check.status, DoctorCheckStatus::Fail);
        assert_eq!(
            report.backup.level,
            vel_api_types::BackupTrustLevelData::Fail
        );
        assert_eq!(
            report.backup.status.state,
            vel_api_types::BackupStatusStateData::Missing
        );
    }

    #[test]
    fn semantic_index_profile_check_warns_for_mixed_revisions() {
        let check = semantic_index_profile_check(&[
            vel_storage::SemanticIndexProfileCount {
                embedding_model: "local_token_overlap_v1".to_string(),
                embedding_revision: "2026-03-18".to_string(),
                record_count: 2,
            },
            vel_storage::SemanticIndexProfileCount {
                embedding_model: "local_token_overlap_v1".to_string(),
                embedding_revision: "2026-01-01".to_string(),
                record_count: 1,
            },
        ]);

        assert_eq!(check.name, "semantic_index_profiles");
        assert_eq!(check.status, DoctorCheckStatus::Warn);
        assert!(check.message.contains("mixed semantic index profiles"));
        assert!(check.message.contains("2026-03-18"));
        assert!(check.message.contains("2026-01-01"));
    }

    #[test]
    fn semantic_source_counts_check_reports_grouped_counts() {
        let check = semantic_source_counts_check(&[
            vel_storage::SemanticSourceKindCount {
                source_kind: "capture".to_string(),
                record_count: 2,
            },
            vel_storage::SemanticSourceKindCount {
                source_kind: "message".to_string(),
                record_count: 1,
            },
        ]);

        assert_eq!(check.name, "semantic_source_counts");
        assert_eq!(check.status, DoctorCheckStatus::Ok);
        assert!(check.message.contains("total=3"));
        assert!(check.message.contains("capture=2"));
        assert!(check.message.contains("message=1"));
    }

    #[test]
    fn semantic_source_counts_check_allows_empty_index() {
        let check = semantic_source_counts_check(&[]);

        assert_eq!(check.name, "semantic_source_counts");
        assert_eq!(check.status, DoctorCheckStatus::Ok);
        assert!(check.message.contains("no indexed semantic records"));
    }

    #[test]
    fn semantic_processing_jobs_check_warns_for_failed_capture_ingest() {
        let check = semantic_processing_jobs_check(&[
            vel_storage::ProcessingJobStatusCount {
                job_type: "capture_ingest".to_string(),
                status: "failed".to_string(),
                job_count: 2,
            },
            vel_storage::ProcessingJobStatusCount {
                job_type: "capture_ingest".to_string(),
                status: "pending".to_string(),
                job_count: 1,
            },
            vel_storage::ProcessingJobStatusCount {
                job_type: "artifact_extract".to_string(),
                status: "failed".to_string(),
                job_count: 9,
            },
        ]);

        assert_eq!(check.name, "semantic_processing_jobs");
        assert_eq!(check.status, DoctorCheckStatus::Warn);
        assert!(check.message.contains("failed capture ingest jobs"));
        assert!(check.message.contains("failed=2"));
        assert!(check.message.contains("pending=1"));
        assert!(!check.message.contains("artifact_extract"));
    }

    #[test]
    fn semantic_processing_jobs_check_allows_pending_capture_ingest() {
        let check = semantic_processing_jobs_check(&[vel_storage::ProcessingJobStatusCount {
            job_type: "capture_ingest".to_string(),
            status: "pending".to_string(),
            job_count: 1,
        }]);

        assert_eq!(check.name, "semantic_processing_jobs");
        assert_eq!(check.status, DoctorCheckStatus::Ok);
        assert!(check.message.contains("ok"));
        assert!(check.message.contains("pending=1"));
    }
}
