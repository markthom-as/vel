# 042 - iOS Square Task Checkboxes

Status: completed

## Context

The iOS Now task rows looked like radio controls and only commitment rows were tappable. Backend task rows with `task_kind: task` rendered a passive icon, so tapping the control appeared to do nothing.

## Scope

1. Replace circular task controls with square checkbox controls.
2. Make both `task` and `commitment` lane rows tappable.
3. Keep event rows non-toggleable with their calendar affordance.
4. Show an updating state while the backend lane mutation is in flight.
5. Preserve the existing complete/reopen contract: incomplete rows move to `completed`; completed rows move back to `next_up`.

## Implementation Notes

- `TodayTab` now renders a shared `laneItemLeadingControl` for all Now lane rows.
- Task and commitment rows use the same square SwiftUI button with a large hit target.
- The toggle helper now accepts both backend task rows and commitment rows, matching the web Now surface behavior.

## Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/042-ios-square-task-checkboxes.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-square-task-checkboxes build -quiet`
