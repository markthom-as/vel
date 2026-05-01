---
title: Now Task Lane Local Completion
status: done
surface: backend, web, apple
---

# Now Task Lane Local Completion

## Context

Checking a Todoist-backed task from iOS or web made the row disappear briefly and then reappear. Both clients use `/v1/now/task-lane`, and that route was treating Todoist writeback as a prerequisite for local lane completion. With writeback disabled or unavailable, the route returned an error before the local commitment status and lane state were persisted.

The Now lane route is a local-first UI state mutation. External provider mutation remains a separate safe-mode-gated capability, but local completion must persist so the visible Now surface does not roll back immediately.

## Scope

- Persist local commitment status and task-lane membership before attempting Todoist completion or reopen writeback.
- Keep invalid task ids and invalid lane names rejected.
- Attempt Todoist writeback as a non-blocking side effect and log failures without reverting local Now state.
- Cover the safe-mode-disabled Todoist path with a regression test.

## Verification

- `cargo test -p veld --test todoist_now_lane_writeback`
- `cargo test -p veld now_task_lane_patch_persists_lane_membership_and_completion_state`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/src/routes/now.rs crates/veld/tests/todoist_now_lane_writeback.rs docs/tickets/phase-6/065-now-task-lane-local-completion.md docs/tickets/phase-6/README.md docs/tickets/README.md`
