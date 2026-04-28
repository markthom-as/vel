# 049: Apple Reminders Writeback Boundary

Status: complete

## Dependencies

- 040-sync-ordering-prerequisites
- 047-semantic-processing-job-health

## Problem

Apple Reminders has a working local read path: VelMac exports an EventKit snapshot and `veld` ingests that snapshot as `reminder_item` signals. The write path is intentionally narrower. The backend can stage reminder create/update/complete intents, but it must not imply native EventKit mutation unless a local executor is configured.

This ticket proves the current boundary: reminder writeback remains safe-mode gated, and when writeback is enabled without a configured local snapshot executor, the intent is queued and linked to an `ExecutorUnavailable` conflict.

## Non-Goals

- Do not enable background reminders sync by default.
- Do not add native EventKit mutation from Rust or `veld`.
- Do not restore deprecated direct `/api/integrations/reminders/*` routes.
- Do not treat snapshot mutation as proof that Apple Reminders itself was updated.

## Ownership

- `clients/apple`: owns EventKit snapshot export.
- `veld` reminders adapter: owns snapshot ingest and bounded local snapshot writes.
- `veld` writeback service: owns queueing, safe-mode gating, and executor-unavailable conflict posture.
- Route handlers: unchanged in this slice.

## Implementation

1. Add a writeback service test for reminders create with writeback enabled but no `reminders_snapshot_path`. **Status: complete.**
2. Assert the operation is queued then marked conflicted with `ExecutorUnavailable`. **Status: complete.**
3. Assert the conflict payload names the missing executor as `local_snapshot`. **Status: complete.**

## Acceptance Criteria

1. Reminder writeback cannot silently succeed when no local executor is configured. **Status: complete.**
2. The operator queue can surface the pending/conflicted writeback through existing conflict machinery. **Status: complete.**
3. The ticket keeps read sync, snapshot writes, and native Apple mutation clearly separated. **Status: complete.**

## Verification

- `cargo test -p veld reminders_writeback_queues_executor_unavailable_without_snapshot`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/src/services/writeback.rs docs/tickets/phase-6/049-apple-reminders-writeback-boundary.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
