---
title: Ordering Conflict Operator Evidence
status: complete
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-28
depends_on:
  - 042-todoist-ordering-conflict-proof
labels:
  - veld
  - operator-queue
  - sync
  - phase-6
---

# Context & Objectives

Ticket `042` proves deterministic upstream-versus-local ordering conflicts for Todoist writebacks. This follow-on keeps the operator surface evidence-backed by exposing local and upstream ordering stamps on conflict action items when those stamps are present in the conflict payload.

# Ownership

- `crates/veld/src/services/operator_queue.rs`: derives read-only action evidence from existing conflict payloads.

# Technical Requirements

- Do not mutate conflict records or writeback records.
- Do not require a new route or DTO.
- Only add ordering evidence when conflict payloads already contain `ordering_stamp`.
- Keep evidence details compact and reviewable: physical timestamp, logical counter, and node id.

# Acceptance Criteria

1. Conflict action items include local and upstream `ordering_stamp` evidence when available. **Status: complete.**
2. Conflict action items without ordering payloads continue to render normally. **Status: complete.**
3. Verification remains local and does not require Todoist network access. **Status: complete.**

# Verification

- `cargo test -p veld action_items_rank_freshness_linking_intervention_and_writeback_bands`
- `git diff --check -- crates/veld/src/services/operator_queue.rs docs/tickets/phase-6/043-ordering-conflict-operator-evidence.md`
