# 050: Apple Reminders Operator Evidence

Status: complete

## Dependencies

- 049-apple-reminders-writeback-boundary

## Problem

Ticket 049 proved that Apple Reminders write intents fail closed when no local snapshot executor is configured. The next narrow operator slice is to make that failure legible in the action queue: the conflict item should identify the unavailable executor rather than only surfacing a generic conflict.

## Non-Goals

- Do not add native EventKit mutation.
- Do not enable background reminders sync.
- Do not restore deprecated Reminders integration routes.
- Do not alter writeback execution semantics.

## Ownership

- `veld` operator queue service: owns action-item evidence.
- `veld` writeback service: remains the owner of queueing and conflict creation.
- `clients/apple`: unchanged.

## Implementation

1. Add executor evidence for `ExecutorUnavailable` conflict payloads that carry an `executor` field. **Status: complete.**
2. Add a Reminders-specific action queue test proving `local_snapshot` is visible on the conflict item. **Status: complete.**

## Acceptance Criteria

1. The operator queue shows an `executor` evidence ref for Reminders no-snapshot conflicts. **Status: complete.**
2. The existing target/provider evidence remains present. **Status: complete.**
3. No Reminders execution behavior changes in this slice. **Status: complete.**

## Verification

- `cargo test -p veld reminders_executor_unavailable_conflict_surfaces_executor_evidence`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/src/services/operator_queue.rs docs/tickets/phase-6/050-apple-reminders-operator-evidence.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
