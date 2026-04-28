use serde::{Deserialize, Serialize};

use crate::UnixSeconds;

/// A single freshness entry for a data source tracked by the operator diagnostics endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreshnessEntryData {
    /// Identifier for the data source (e.g. worker ID or source name).
    pub source: String,
    /// Unix timestamp of last successful heartbeat or sync for this source.
    pub last_seen_at: Option<UnixSeconds>,
    /// Freshness status: "fresh" | "stale" | "missing"
    pub status: String,
}

/// Count of semantic memory records for one persisted embedding profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticIndexProfileData {
    pub embedding_model: String,
    pub embedding_revision: String,
    pub record_count: u64,
}

/// Count of semantic memory records for one indexed source kind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticSourceKindCountData {
    pub source_kind: String,
    pub record_count: u64,
}

/// Count of currently open or acknowledged conflict cases for one provider grouping.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictCaseSummaryCountData {
    pub kind: String,
    pub status: String,
    pub family: String,
    pub provider_key: String,
    pub case_count: u64,
}

/// Operator diagnostics payload — surfaces currently available sync/capability state.
/// Returned by GET /api/diagnostics (operator-authenticated).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsData {
    /// Node ID of the authority node.
    pub node_id: String,
    /// Human-readable display name for the authority node.
    pub node_display_name: String,
    /// Unix timestamp when this diagnostics snapshot was generated.
    pub generated_at: UnixSeconds,
    /// Overall sync status: "ready" | "degraded" | "offline" | "unknown"
    pub sync_status: String,
    /// Count of currently active (registered) workers.
    pub active_workers: u32,
    /// Unique capability strings advertised across all active workers.
    pub capability_summary: Vec<String>,
    /// Per-source freshness entries derived from active worker heartbeat data.
    pub freshness_entries: Vec<FreshnessEntryData>,
    /// Semantic-memory records grouped by persisted embedding model/revision.
    #[serde(default)]
    pub semantic_index_profiles: Vec<SemanticIndexProfileData>,
    /// Semantic-memory records grouped by source kind.
    #[serde(default)]
    pub semantic_source_counts: Vec<SemanticSourceKindCountData>,
    /// Open or acknowledged conflict cases grouped by kind/status/provider.
    #[serde(default)]
    pub conflict_summary_counts: Vec<ConflictCaseSummaryCountData>,
}
