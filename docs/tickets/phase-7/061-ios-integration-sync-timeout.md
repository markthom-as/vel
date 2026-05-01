# Ticket 061: iOS Integration Sync Timeout

## Owner
- Codex

## Status
- Complete

## Context
The iOS shell reports Calendar and Todoist refresh failures even when `veld` is running and the backend sync routes eventually succeed. The shared Apple authorized request helper uses a 5 second timeout, while `/v1/sync/calendar` can legitimately take longer on a populated local dataset.

## Goals
- Let iOS-triggered integration sync calls wait long enough for valid backend sync completion.
- Preserve the shorter timeout for normal operator API calls.
- Keep backend-owned sync semantics unchanged.

## Non-goals
- Changing Google Calendar or Todoist credential configuration.
- Reworking the Now refresh sequence.
- Adding new backend sync routes.

## Acceptance Criteria
- iOS integration sync calls can use a sync-specific timeout longer than 5 seconds.
- Existing generic authorized API calls still default to the current short timeout.
- `make apple-build` succeeds.
