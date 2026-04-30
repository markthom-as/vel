---
title: Todoist Overdue Due Date Reconciliation
status: done
surface: backend
---

# Todoist Overdue Due Date Reconciliation

## Context

Todoist `due` values are Vel's do/scheduling dates. They control whether a task is overdue. Todoist `deadline` values are separate hard cutoffs and should remain a visual boundary, not the source of Vel overdue state.

Some legacy or imported Todoist commitments can have the upstream task ID only in `metadata_json.todoist_id` instead of the canonical `source_id = todoist_<id>`. Credential-backed Todoist sync only matched by canonical `source_id`, so moved or unscheduled Todoist tasks could leave the old commitment row with stale `due_at`, causing web and iOS to keep showing overdue.

## Scope

- Match Todoist sync records by canonical `source_id` first.
- Fall back to `metadata_json.todoist_id` for legacy/imported commitments.
- Preserve due/deadline semantics: `due_at` is cleared when Todoist no longer has a due/do date, and deadline remains separate metadata.

## Verification

- `cargo test -p veld todoist_sync_matches_legacy_metadata_id_and_clears_removed_due_date -- --nocapture`

