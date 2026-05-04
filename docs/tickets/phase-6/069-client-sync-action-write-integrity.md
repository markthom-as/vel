---
title: Client Sync Action Write Integrity
status: planned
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

- `cargo test -p veld client_sync`
- `cargo fmt --all --check`
