---
title: iOS Now Remove Overview Panel Header
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 029-ios-now-header-metric-badges-and-sync-icon.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The top app header already provides the `Vel Now` row and compact status badges. The first scroll section still repeated a collapsible `Now` panel header, creating redundant hierarchy before the next calendar event and task completion progress.

# Requirements

1. Remove the in-content Now collapsible panel header.
2. Keep the next calendar event immediately below the `Vel Now` top row.
3. Keep the task completion label and progress bar immediately below the next calendar event.
4. Preserve the rest of the Now section ordering: nudges, active tasks, next up, inbox, backlog, completed, calendar.

# Implementation Notes

- Removed the `overviewExpanded` state.
- Simplified `nowOverviewSection` to always render only the next calendar line and task completion progress.
- Removed the Now screen's top scroll fade so the first summary line remains readable directly under the header.
- Kept the existing top-row header badges and sync badge unchanged.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the compact Now top hierarchy.
