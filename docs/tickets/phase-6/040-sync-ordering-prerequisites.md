---
title: Sync Ordering Prerequisites
status: planned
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

# Ownership

- `vel-core`: owns `NodeIdentity` and ordering value semantics.
- `vel-storage`: owns any persistence contract or migration planning needed for ordering metadata.
- `veld`: owns sync service integration planning and conflict diagnostics, but this ticket should avoid broad reconciliation changes unless the prerequisite contract is complete.
- `vel-api-types`: only changes if diagnostics or operator-facing transport contracts are explicitly updated in the same slice.

# Technical Requirements

- Define `NodeIdentity` as a durable node-origin discriminant with serialization, display, validation, and test coverage expectations.
- Choose the ordering primitive for Phase 6 implementation: HLC or an explicitly approved equivalent.
- Document tie-break rules, clock drift assumptions, monotonicity expectations, and replay behavior.
- Specify which first entity or sync flow is safe for the initial conflict proof.
- Keep route handlers thin and keep sync policy in `veld` services or lower layers, not UI shells.

# Non-Goals

- No broad multi-entity reconciliation rollout.
- No hosted/cloud rendezvous or identity provider work.
- No external connect or delegated-runtime launch behavior.
- No UI-only conflict policy.

# Implementation Steps

1. Verify whether `NodeIdentity` already exists in `vel-core`; if it does, document and test the existing type instead of creating a parallel type.
2. Add or update the ordering primitive contract in `vel-core` with comparator and tie-break tests.
3. Record storage metadata needs before adding migrations.
4. Add a focused conflict-proof plan for one sync flow, with exact fixture inputs and expected resolved state.
5. Update nearby docs or tickets if the selected primitive supersedes historical HLC wording.

# Acceptance Criteria

1. `NodeIdentity` has one canonical Rust home and no competing ad hoc string identity semantics in the new work.
2. Ordering comparison and tie-break behavior are specified and unit-testable.
3. The first conflict-proof flow is named with file/module ownership and fixture expectations.
4. Follow-on implementation can proceed without choosing architecture.

# Verification

- `cargo test -p vel-core ordering`
- `cargo test -p vel-core node_identity`
- `rg -n "NodeIdentity|HLC|hybrid logical|ordering" crates/vel-core crates/veld docs/tickets`
- `git diff --check -- docs/tickets/phase-6/040-sync-ordering-prerequisites.md`
