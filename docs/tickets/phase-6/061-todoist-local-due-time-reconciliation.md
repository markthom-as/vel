---
title: Todoist Local Due Time Reconciliation
status: done
surface: backend, web
---

# Todoist Local Due Time Reconciliation

## Context

Todoist due dates are Vel do dates. All-day Todoist due dates should stay in today's work until the local day has passed, while Todoist due times should be interpreted in the user's local timezone when upstream sends a floating datetime.

The Now surface was still showing moved or same-day Todoist work as overdue because three cases were conflated:

- all-day `due.date` values stored at UTC midnight looked overdue later the same local day
- open local Todoist commitments missing from the active upstream task list stayed open forever
- floating Todoist due datetimes without an explicit timezone were parsed as UTC instead of local time

## Scope

- Persist Todoist `due` metadata and `has_due_time` during sync.
- Use Todoist all-day `due.date` for Now overdue labels instead of UTC-midnight timestamps.
- Cancel open Todoist commitments that are absent from the active upstream Todoist task list after a successful sync.
- Parse floating Todoist due/deadline datetimes in the resolved local timezone.

## Verification

- `cargo test -p veld todoist --lib -- --nocapture` passed all newly added tests; one pre-existing timestamp-format assertion still fails in `completed_task_after_close_marks_task_done_when_follow_up_get_is_missing`.
- `cargo test -p veld todoist_all_day_due --lib -- --nocapture`
- Live `POST /v1/sync/todoist`
- Live `/v1/now` overdue-item inspection
