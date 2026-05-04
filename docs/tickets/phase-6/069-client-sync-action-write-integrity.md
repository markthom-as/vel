---
title: Client Sync Action Write Integrity
status: done
surface: backend, sync, provenance
---

# Client Sync Action Write Integrity

## Context

Client sync action application can currently return `applied` while swallowing required related writes such as nudge lifecycle events, related commitment mutation, or signal insertion for capture actions. This weakens provenance and can make client-visible success disagree with durable state.

## Scope

- Treat required lifecycle, provenance, and related-state writes as part of the action result.
- Return rejected or partial status with an operator-readable error when those writes fail.
- Preserve idempotent no-op semantics where the target object is already in the requested terminal state.
- Add focused tests for at least one nudge action and one capture action failure path.

## Non-Goals

- Redesign client sync DTOs unless a narrow status extension is required.
- Implement full distributed conflict reconciliation.
- Change worker queue claiming behavior.

## Verification

- `cargo test -p veld --lib nudge_done_action_rejects_when_related_commitment_write_fails`
- `cargo test -p veld --lib capture_create_action_rejects_when_required_signal_write_fails`
- `cargo test -p veld --lib client_action_batch_can_create_commitment`
- `cargo test -p veld --lib validation_request_action_is_persisted_as_signal`
- `cargo fmt --all --check`
