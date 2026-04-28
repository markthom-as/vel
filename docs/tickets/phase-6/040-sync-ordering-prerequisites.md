---
title: Sync Ordering Prerequisites
status: in-progress
owner: staff-eng
type: architecture
priority: high
created: 2026-04-28
depends_on:
  - 005-hlc-sync-implementation
labels:
  - vel-core
  - vel-storage
  - veld
  - sync
  - phase-6
---

# Context & Objectives

Historical ticket `005-hlc-sync-implementation.md` is re-scoped into Phase 6, but it is too broad to hand directly to an implementation agent. This ticket locks the smallest prerequisite slice: node identity, deterministic ordering semantics, and the proof boundary for conflict decisions.

The goal is not to wire every sync entity. The goal is to make the ordering primitive and conflict-proof contract impossible to guess incorrectly.

# Current Baseline

`vel-core` already owns the canonical primitives:

- `crates/vel-core/src/node_identity.rs`: `NodeIdentity`
- `crates/vel-core/src/ordering.rs`: `OrderingStamp`

The active contract is broader than the historical UUID-only wording: generated identities are UUID-like, but configured stable node names such as `vel-desktop` are valid durable node-origin discriminants. Ordering compares physical timestamp, then logical counter, then opaque node identity as a deterministic tie-breaker.

# Storage Metadata Boundary

No new migration is required for the first proof slice. Existing storage already persists ordering metadata in the two seams needed for a bounded conflict proof:

- `upstream_object_refs.ordering_stamp_json` via `crates/vel-storage/src/repositories/upstream_refs_repo.rs`
- `writeback_operations.ordering_stamp_json` via `crates/vel-storage/src/repositories/writeback_operations_repo.rs`

Follow-on sync work should read and compare those stored `OrderingStamp` values before adding ordering columns to other tables. New table-wide ordering fields are out of scope until one conflict flow proves the policy.

# First Conflict-Proof Flow

Use Todoist task writeback versus upstream task observation as the first proof target.

File ownership for the follow-on implementation:

- `crates/vel-storage/src/repositories/upstream_refs_repo.rs`: ensure upstream task refs round-trip ordering stamps used for comparison.
- `crates/vel-storage/src/repositories/writeback_operations_repo.rs`: expose queued writeback ordering stamps when selecting candidate conflicts.
- `crates/veld/src/services/writeback.rs`: compare the local writeback stamp with the latest upstream ref stamp for the same provider/external target and open an `UpstreamVsLocal` conflict when the upstream side wins.
- `crates/veld/src/services/operator_queue.rs`: keep conflict surfacing read-only and evidence-backed through existing `ConflictCaseRecord`/action item paths.

Fixture expectation:

1. local node `node-alpha` queues a Todoist update for external task `todo_1` with `OrderingStamp(physical_ts=100, logical_counter=1, node_id=node-alpha)`.
2. upstream observation records the same external task with `OrderingStamp(physical_ts=101, logical_counter=0, node_id=todoist-sync)`.
3. conflict classifier compares the stamps and opens an `UpstreamVsLocal` conflict instead of applying the queued writeback silently.
4. repeating the same inputs produces the same conflict decision and operator evidence.

# Ownership

- `vel-core`: owns `NodeIdentity` and ordering value semantics.
- `vel-storage`: owns any persistence contract or migration planning needed for ordering metadata.
- `veld`: owns sync service integration planning and conflict diagnostics, but this ticket should avoid broad reconciliation changes unless the prerequisite contract is complete.
- `vel-api-types`: only changes if diagnostics or operator-facing transport contracts are explicitly updated in the same slice.

# Technical Requirements

- Preserve `NodeIdentity` as the durable node-origin discriminant with serialization, display, and test coverage expectations.
- Use `OrderingStamp` as the Phase 6 ordering primitive unless a later design record explicitly supersedes it.
- Document tie-break rules, clock drift assumptions, monotonicity expectations, and replay behavior.
- Specify which first entity or sync flow is safe for the initial conflict proof.
- Keep route handlers thin and keep sync policy in `veld` services or lower layers, not UI shells.

# Non-Goals

- No broad multi-entity reconciliation rollout.
- No hosted/cloud rendezvous or identity provider work.
- No external connect or delegated-runtime launch behavior.
- No UI-only conflict policy.

# Implementation Steps

1. Verify whether `NodeIdentity` already exists in `vel-core`; if it does, document and test the existing type instead of creating a parallel type. **Status: complete for the current baseline.**
2. Add or update the ordering primitive contract in `vel-core` with comparator and tie-break tests. **Status: complete for the current baseline.**
3. Record storage metadata needs before adding migrations. **Status: complete for the first proof slice; existing JSON stamp columns are sufficient.**
4. Add a focused conflict-proof plan for one sync flow, with exact fixture inputs and expected resolved state. **Status: complete for the first proof slice.**
5. Update nearby docs or tickets if the selected primitive supersedes historical HLC wording.

# Acceptance Criteria

1. `NodeIdentity` has one canonical Rust home and no competing ad hoc string identity semantics in the new work. **Status: complete for the current baseline.**
2. Ordering comparison and tie-break behavior are specified and unit-testable. **Status: complete for the current baseline.**
3. The first conflict-proof flow is named with file/module ownership and fixture expectations. **Status: complete for the first proof slice.**
4. Follow-on implementation can proceed without choosing architecture. **Status: complete for the first proof slice.**

# Verification

- `cargo test -p vel-core ordering`
- `cargo test -p vel-core node_identity`
- `rg -n "NodeIdentity|HLC|hybrid logical|ordering" crates/vel-core crates/veld docs/tickets`
- `git diff --check -- docs/tickets/phase-6/040-sync-ordering-prerequisites.md`
