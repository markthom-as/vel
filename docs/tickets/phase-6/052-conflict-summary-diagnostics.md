# 052: Conflict Summary Diagnostics

Status: complete

## Dependencies

- 040-sync-ordering-prerequisites
- 042-todoist-ordering-conflict-proof
- 043-ordering-conflict-operator-evidence
- 049-apple-reminders-writeback-boundary
- 050-apple-reminders-operator-evidence

## Problem

Phase 6 now creates operator-visible conflict cases for ordering conflicts and unavailable local executors. Operators can inspect individual conflict items through the action queue, but the diagnostics endpoint does not expose a compact pressure summary for current conflict classes.

This ticket adds a read-only diagnostics count grouped by conflict kind, status, integration family, and provider.

## Non-Goals

- Do not change conflict resolution semantics.
- Do not expose conflict payload contents through diagnostics.
- Do not add a new route.
- Do not resolve, dismiss, or acknowledge conflicts automatically.

## Ownership

- `vel-storage`: owns grouped conflict-case counts.
- `vel-api-types`: owns diagnostics DTO shape.
- `veld` diagnostics route: maps storage counts to transport DTOs.
- `clients/web`: accepts the new optional diagnostics field.

## Implementation

1. Add storage grouping for open or acknowledged conflict cases. **Status: complete.**
2. Expose `conflict_summary_counts` on `/api/diagnostics`. **Status: complete.**
3. Update the web diagnostics decoder with an absent-field default. **Status: complete.**

## Acceptance Criteria

1. Diagnostics expose conflict pressure without leaking local or upstream payloads. **Status: complete.**
2. Counts are grouped by conflict kind, status, family, and provider key. **Status: complete.**
3. Resolved/dismissed/expired conflict cases do not count as active pressure. **Status: complete.**
4. Existing diagnostics callers remain compatible through a default empty array when the field is absent. **Status: complete.**

## Verification

- `cargo test -p vel-storage conflict_case_summary_counts`
- `cargo test -p veld diagnostics_endpoint_includes_semantic_index_profiles`
- `cd clients/web && npx eslint src/types.ts`
- `cargo fmt --all --check`
- `git diff --check -- crates/vel-storage/src/db.rs crates/vel-storage/src/lib.rs crates/vel-storage/src/repositories/conflict_cases_repo.rs crates/vel-api-types/src/diagnostics.rs crates/veld/src/routes/diagnostics.rs crates/veld/src/app/tests.rs clients/web/src/types.ts docs/tickets/phase-6/052-conflict-summary-diagnostics.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
