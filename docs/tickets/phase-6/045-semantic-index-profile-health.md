---
title: Semantic Index Profile Health
status: complete
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-28
depends_on:
  - 041-semantic-memory-contract-lock
  - 044-semantic-recall-profile-diagnostics
labels:
  - vel-storage
  - veld
  - doctor
  - memory
  - phase-6
---

# Context & Objectives

Ticket `041` requires stale/mixed-index behavior to be defined before adding a second embedding revision or backend. Ticket `044` made profile metadata visible per hit. This ticket adds the first local health diagnostic: group indexed records by persisted embedding model and revision, and warn when more than one profile is present.

This does not add a rebuild runner, new embedding backend, migration, or hosted dependency.

# Ownership

- `crates/vel-storage/src/repositories/semantic_memory_repo.rs`: groups persisted semantic-memory records by embedding model/revision.
- `crates/vel-storage/src/db.rs`: exposes the storage-facing profile-count record and method.
- `crates/veld/src/services/doctor.rs`: surfaces mixed profiles as a warning.

# Technical Requirements

- Count persisted `semantic_memory_records` by `embedding_model` and `embedding_revision`.
- Treat zero indexed records as OK.
- Treat exactly one profile as OK.
- Treat more than one profile as WARN, not FAIL, because mixed profiles are reviewable but not corrupt by themselves.
- Keep the diagnostic local-first and read-only.

# Acceptance Criteria

1. Storage can report semantic index profile counts. **Status: complete.**
2. `vel doctor` warns when multiple semantic index profiles are present. **Status: complete.**
3. No schema, route, hosted service, or rebuild behavior is introduced. **Status: complete.**

# Verification

- `cargo test -p vel-storage semantic_index_profile_counts`
- `cargo test -p veld semantic_index_profile_check`
- `git diff --check -- crates/vel-storage/src/db.rs crates/vel-storage/src/lib.rs crates/vel-storage/src/repositories/semantic_memory_repo.rs crates/veld/src/services/doctor.rs docs/tickets/phase-6/045-semantic-index-profile-health.md`
