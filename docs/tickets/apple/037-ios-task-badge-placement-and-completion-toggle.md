---
title: iOS Task Badge Placement and Completion Toggle
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 036-ios-composer-attachments-and-overdue-day-badge.md
labels:
  - apple
  - ios
  - now
  - tasks
---

# Context

Task rows need to match the compact web hierarchy more closely: the status metadata that drives scanning belongs at the top-right of each task pill, while tags should stay as task descriptors below the title. The iOS checkbox should also behave like a real task completion control rather than a lane-only affordance.

# Requirements

1. Move due-date and priority display to the top-right of each task row.
2. Remove priority tags from the lower tag strip.
3. Color-code priority badges consistently.
4. Tapping an incomplete task checkbox completes the task through the backend Now task-lane route.
5. Tapping a completed task checkmark reopens the task to the `next_up` lane.

# Implementation Notes

- Priority remains derived from the existing `P1`-`P4` tags emitted by the backend Now task lane contract.
- Priority colors use red for `P1`, orange for `P2`, blue for `P3`, and secondary gray for `P4`.
- The checkbox now goes through a single `toggleLaneItemCompletion` helper so the visible row button and context menu stay aligned.
- Reopening completed work targets `next_up`, avoiding an unexpected promotion into active task.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/037-ios-task-badge-placement-and-completion-toggle.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-task-badges-completion build -quiet`
- Simulator screenshot after installing the built app.
