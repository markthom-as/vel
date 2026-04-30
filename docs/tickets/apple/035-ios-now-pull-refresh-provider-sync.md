---
title: iOS Now Pull Refresh Provider Sync
status: done
surface: apple-ios
---

# iOS Now Pull Refresh Provider Sync

## Context

The iOS Now page already supported pull-to-refresh, but the action only reloaded Vel's current backend/cache state. It did not explicitly ask the backend to refresh provider-backed sources first, so Todoist and Calendar could remain stale until their background loops ran.

## Scope

- Change the Now page pull-to-refresh action to refresh provider-backed sources before repainting `Now`.
- Keep provider truth in the backend by calling existing `/v1/sync/*` surfaces rather than adding client-owned integration state.
- Limit provider sync attempts to configured/connected sources when integration posture is available.
- Fall back to Calendar and Todoist when integration posture has not loaded yet.

## Implementation

- Added `VelClientStore.refreshNowSurfaceSources()`.
- The method performs a normal route/state refresh first, syncs configured Now-relevant sources, then reloads `Now` again.
- The Now page `.refreshable` now calls the new method.

## Verification

- `swift build --package-path clients/apple/VelAPI`

