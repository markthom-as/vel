---
title: Todoist Duplicate Overdue Cleanup And Icon Badge
status: done
surface: backend, web, apple
---

# Todoist Duplicate Overdue Cleanup And Icon Badge

## Context

Todoist due dates are Vel's do dates and are the only source for task overdue state. Todoist deadlines are hard cutoffs that should remain visually separate and must not cause task rows to say "Overdue".

After due-date reconciliation, stale duplicate Todoist commitments can still appear if both a canonical `source_id = todoist_<id>` row and a legacy metadata-matched row exist. The canonical row can be current while the stale duplicate remains open with an old `due_at`, causing web and iOS Now surfaces to keep showing an overdue item.

## Scope

- Cancel duplicate open Todoist commitments during sync when they match the same upstream Todoist task as the canonical persisted commitment.
- Mark cancelled duplicates with reconciliation metadata that points to the canonical commitment.
- Keep deadline labels separate from overdue labels in iOS task rows.
- Render the task-row overdue badge as an icon-only red clock in web and iOS while preserving an accessible "Overdue" label.

## Verification

- `cargo test -p veld todoist_sync_ -- --nocapture`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS Simulator' build`
- `npm --prefix clients/web test -- NowView.test.tsx` currently blocked by missing embedded Rust bridge runtime in the local web test environment.
- `curl -sS http://127.0.0.1:4130/v1/health`
- `curl -sS -X POST http://127.0.0.1:4130/v1/sync/todoist`
- `/v1/now` check for Todoist lane items with `is_overdue: true`
