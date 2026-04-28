---
title: Todoist Ordering Conflict Proof
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-04-28
depends_on:
  - 040-sync-ordering-prerequisites
labels:
  - vel-storage
  - veld
  - sync
  - todoist
  - phase-6
---

# Context & Objectives

Ticket `040` selected Todoist task writeback versus upstream task observation as the first deterministic ordering proof. This ticket implements that proof in two narrow slices:

1. expose persisted writeback ordering stamps from storage without changing the public writeback DTO shape.
2. compare queued local writeback stamps against latest upstream task observation stamps and open an `UpstreamVsLocal` conflict when the upstream side wins.

The goal is a replayable local proof for one sync flow, not broad multi-provider reconciliation.

# Ownership

- `crates/vel-storage/src/repositories/writeback_operations_repo.rs`: expose writeback operations with their persisted `ordering_stamp_json`.
- `crates/vel-storage/src/db.rs`: provide the storage-facing record and method.
- `crates/veld/src/services/writeback.rs`: follow-on comparison and conflict opening service.
- `crates/veld/src/services/operator_queue.rs`: read-only surfacing only if existing conflict action items need evidence tuning.

# Technical Requirements

- Preserve `WritebackOperationRecord` as the transport/domain writeback record; do not add persistence-only ordering metadata to API DTOs by accident.
- Add a storage-facing wrapper that pairs `WritebackOperationRecord` with its persisted `OrderingStamp`.
- Keep ordering comparison semantics delegated to `vel-core::OrderingStamp`.
- For the service follow-on, compare only same-family, same-provider, same-external-target Todoist task records.
- When upstream ordering wins, open `ConflictCaseKind::UpstreamVsLocal`, mark the writeback `Conflicted`, and include local/upstream ordering evidence in payloads.

# Current Slice

The implementation landed in two narrow slices:

- expose queued writebacks with ordering stamps.
- verify inserted `ordering_stamp_json` round-trips unchanged.
- expose latest upstream refs by same family/provider/external target.
- compare queued Todoist writeback stamps against upstream observation stamps in `veld`.
- open an `UpstreamVsLocal` conflict and mark the writeback `Conflicted` when upstream ordering wins.

# Acceptance Criteria

1. A queued Todoist writeback can be listed with its persisted `OrderingStamp`. **Status: complete.**
2. Existing writeback list/get APIs remain unchanged for callers that do not need ordering metadata. **Status: complete.**
3. Follow-on `veld` service work can consume ordering stamps without changing storage schema. **Status: complete.**
4. Verification is local-first and does not require Todoist network access. **Status: complete.**

# Verification

- `cargo test -p vel-storage writeback_operations`
- `cargo test -p vel-storage upstream_refs_repo`
- `cargo test -p veld todoist_ordering_conflict`
- `cargo test -p vel-core ordering`
- `git diff --check -- crates/vel-storage/src/repositories/writeback_operations_repo.rs crates/vel-storage/src/repositories/upstream_refs_repo.rs crates/vel-storage/src/db.rs crates/veld/src/services/writeback.rs docs/tickets/phase-6/042-todoist-ordering-conflict-proof.md`
