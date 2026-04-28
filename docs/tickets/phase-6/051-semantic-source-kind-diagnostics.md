# 051: Semantic Source Kind Diagnostics

Status: complete

## Dependencies

- 041-semantic-memory-contract-lock
- 044-semantic-recall-profile-diagnostics
- 048-message-artifact-semantic-source-contract

## Problem

Phase 6 now indexes multiple semantic source kinds, including captures, messages, artifacts, projects, notes, transcript notes, threads, and people. Existing diagnostics expose embedding profile counts, but operators cannot see which source kinds are represented without shelling into storage or inferring from recall behavior.

This ticket adds a read-only diagnostic count grouped by semantic source kind.

## Non-Goals

- Do not change semantic ranking, rebuild behavior, or indexing policy.
- Do not add a storage migration.
- Do not expose record contents or provenance payloads.
- Do not add a new route; use the existing diagnostics endpoint.

## Ownership

- `vel-storage`: owns grouped semantic source-kind counts.
- `vel-api-types`: owns diagnostics DTO shape.
- `veld` diagnostics route: maps storage counts to transport DTOs.
- `clients/web`: accepts the new diagnostics field.

## Implementation

1. Add storage grouping by `semantic_memory_records.source_kind`. **Status: complete.**
2. Expose `semantic_source_counts` on `/api/diagnostics`. **Status: complete.**
3. Update the web diagnostics decoder for the new optional field. **Status: complete.**

## Acceptance Criteria

1. Storage reports source-kind counts without exposing record text. **Status: complete.**
2. `/api/diagnostics` includes `semantic_source_counts`. **Status: complete.**
3. Existing diagnostics callers remain compatible through a default empty array when the field is absent. **Status: complete.**

## Verification

- `cargo test -p vel-storage semantic_source_kind_counts`
- `cargo test -p veld diagnostics_endpoint_includes_semantic_index_profiles`
- `cd clients/web && npx eslint src/types.ts`
- `cargo fmt --all --check`
- `git diff --check -- crates/vel-storage/src/db.rs crates/vel-storage/src/lib.rs crates/vel-storage/src/repositories/semantic_memory_repo.rs crates/vel-api-types/src/diagnostics.rs crates/veld/src/routes/diagnostics.rs crates/veld/src/app/tests.rs clients/web/src/types.ts docs/tickets/phase-6/051-semantic-source-kind-diagnostics.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
