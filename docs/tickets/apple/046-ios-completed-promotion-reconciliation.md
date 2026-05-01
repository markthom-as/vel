# 046 - iOS Completed Promotion Reconciliation

Status: completed

## Context

The optimistic Completed promotion could still lose a task when the backend response stopped reporting the id in open lanes but did not yet include it in Completed. The previous reconciler treated "not open" as confirmation and removed the local promoted snapshot, which made tasks such as "take fiber" disappear from all visible lanes.

## Scope

1. Keep a locally promoted completed task visible in Completed until the backend explicitly returns that id in Completed.
2. Do not clear local promotion solely because the server stopped reporting the task in open lanes.
3. If the task-lane mutation fails, remove the local promotion so the task can return to its source lane.

## Implementation Notes

- `reconcileLocalCompletionState` now clears local promoted rows only when the backend Completed lane contains the same id.
- `toggleLaneItemCompletion` uses the `Bool` result from `updateNowTaskLane` to roll back local promotion on a failed request.

## Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/046-ios-completed-promotion-reconciliation.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-completed-promotion-reconcile build -quiet`
