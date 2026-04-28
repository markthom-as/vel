# 047: Semantic Processing Job Health

Status: complete

## Dependencies

- 041-semantic-memory-contract-lock
- 045-semantic-index-profile-health

## Problem

Capture insertion writes a local semantic record and enqueues a `capture_ingest` processing job. That queue trail is part of the Phase 6 semantic-memory contract, but operators previously had no narrow health view for whether capture ingest jobs were accumulating failures.

This ticket keeps the slice intentionally diagnostic-only. It does not convert semantic indexing into a background rebuild worker, change queue semantics, or widen processing-job ownership.

## Ownership

- `vel-storage`: owns grouped `processing_jobs` status counts.
- `veld` doctor service: owns operator-readable health interpretation for semantic capture-ingest jobs.
- Route handlers and API DTOs: unchanged in this slice.

## Implementation

1. Add a storage aggregate for `processing_jobs` grouped by `job_type` and `status`. **Status: complete.**
2. Add a `semantic_processing_jobs` doctor check that reports `capture_ingest` counts. **Status: complete.**
3. Warn only when `capture_ingest` jobs have failed; pending/running jobs remain visible but are not failures by themselves. **Status: complete.**

## Acceptance Criteria

1. Storage can report processing-job counts without exposing payload JSON. **Status: complete.**
2. `vel doctor` includes a `semantic_processing_jobs` check. **Status: complete.**
3. Failed `capture_ingest` jobs produce a warning with counts. **Status: complete.**
4. Non-semantic processing job failures do not affect this semantic-specific check. **Status: complete.**

## Verification

- `cargo test -p vel-storage processing_job_status_counts`
- `cargo test -p veld semantic_processing_jobs_check`
- `cargo fmt --all --check`
- `git diff --check -- crates/vel-storage/src/db.rs crates/vel-storage/src/lib.rs crates/vel-storage/src/repositories/processing_jobs_repo.rs crates/veld/src/services/doctor.rs docs/tickets/phase-6/047-semantic-processing-job-health.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
