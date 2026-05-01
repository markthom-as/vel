---
title: Now Completed Task Recent Window
status: done
surface: backend, web
---

# Now Completed Task Recent Window

## Context

Completed tasks were not appearing in the Now completed drawer even though Todoist had recent completions. The active Todoist sync correctly removes completed tasks from the active task list, but missing active tasks can be cancelled locally before the provider completed-task query confirms completion.

The completed drawer also used the Vel current-day rollover window only. Recent evening completions before the 4 AM local rollover boundary could disappear from the visible completed section even though they are still recent and useful on Now.

## Scope

- Include cancelled Todoist commitments as base records when Todoist's completed endpoint confirms completion.
- Query completed provider tasks from the previous local-day window through the current day end.
- Keep completed lane rows labeled `Done` and not overdue, even when their original due date is in the past.

## Verification

- `cargo test -p veld completed_today --lib -- --nocapture`
- `cargo test -p veld completed_lane_due_label_is_done_even_when_due_date_is_past --lib -- --nocapture`
- Live `/v1/now` completed drawer inspection
- Browser verification at `http://localhost:5173/` showing `COMPLETED (3)` and expanded rows with `DONE`
