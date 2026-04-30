---
title: Now Priority Tags For Web And Mobile
status: done
surface: backend, web, apple
---

# Now Priority Tags For Web And Mobile

## Context

Todoist priorities arrive as numeric values where `4` is highest and `1` is lowest. Vel surfaces should render those as user-facing tags where `P1` is highest and `P4` is lowest.

Web and iOS already render Now lane item `tags`, so the durable boundary is the Now API task projection.

## Scope

- Normalize Todoist priority metadata into a `P1`-`P4` tag on Now task lane items.
- Prepend the priority tag before ordinary labels so mobile tag truncation keeps it visible.
- Suppress duplicate existing `P1`-`P4` labels from upstream labels.

## Verification

- `cargo test -p veld now_task_renders_todoist_priority_as_p_tag_before_labels --lib -- --nocapture`
- `cargo test -p veld high_priority_beats_plain_backlog_task --lib -- --nocapture`
- Live `POST /v1/sync/todoist`
- Live browser verification at `http://localhost:5173/` showing `P1`-`P4` tags in `NEXT UP`
