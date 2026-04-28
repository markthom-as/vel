# 059: Semantic Source Doctor Check

Status: complete

## Dependencies

- 051-semantic-source-kind-diagnostics
- 057-system-semantic-source-breakdown

## Problem

Phase 6 exposes semantic source-kind counts through `/api/diagnostics` and the web System surface, but `vel doctor` only reported semantic index profiles and processing-job health. Operators using the CLI could not quickly confirm which semantic source kinds were indexed without switching surfaces.

This ticket adds a read-only doctor check over the existing storage count query.

## Non-Goals

- Do not change semantic indexing behavior.
- Do not change semantic ranking, recall filters, or provenance.
- Do not add a route, DTO, migration, or web UI behavior.
- Do not warn on missing source kinds; an empty semantic index is still valid for a fresh local install.

## Ownership

- `crates/veld/src/services/doctor.rs`: owns doctor check construction and status semantics.
- `docs/tickets/README.md`: owns top-level ticket navigation for this shipped slice.

## Implementation

1. Add a `semantic_source_counts` doctor check using existing storage source-kind counts. **Status: complete.**
2. Report an OK empty-index state when no semantic records exist. **Status: complete.**
3. Report compact per-kind counts and total count when records exist. **Status: complete.**

## Acceptance Criteria

1. `vel doctor` includes a `semantic_source_counts` check. **Status: complete.**
2. The check is read-only and never changes semantic records or processing jobs. **Status: complete.**
3. Tests cover both populated and empty-index messages. **Status: complete.**

## Verification

- `cargo test -p veld semantic_source_counts_check`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/src/services/doctor.rs docs/tickets/phase-6/059-semantic-source-doctor-check.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
