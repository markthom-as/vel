---
title: Now Command Service Transaction
status: done
surface: backend, now, storage
---

# Now Command Service Transaction

## Context

The `/v1/now/task-lane` and `/v1/now/task-due` route handlers currently perform business validation, commitment mutation, current-context mutation, and Todoist writeback orchestration directly in the route module. This violates the route/service boundary and makes the multi-write local state transition hard to reason about.

## Scope

- Move Now task-lane and task-due mutations into `veld` Now application-service functions.
- Keep routes thin: deserialize, call the service, map the service result to transport DTOs.
- Use a single storage transaction for required local writes where the repository layer supports it.
- Keep Todoist writeback as a non-blocking external side effect after the local mutation decision.
- Preserve current API response shape.
- Add or update focused tests for lane and due-date mutation behavior.

## Non-Goals

- Redesign the Now response DTOs.
- Change provider writeback policy beyond preserving the existing local-first behavior.
- Rewrite the full Now projection builder.

## Verification

- `cargo test -p vel-storage update_commitment`
- `cargo test -p veld now_task_lane_patch_persists_lane_membership_and_completion_state`
- `cargo test -p veld --lib now_task_lane_patch_assigns_next_up_commitment_to_current_day`
- `cargo test -p veld --lib now_task_due_patch`
- `cargo test -p veld --test todoist_now_lane_writeback`
- `cargo fmt --all --check`
