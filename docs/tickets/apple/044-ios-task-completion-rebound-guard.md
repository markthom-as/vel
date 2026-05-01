# 044 - iOS Task Completion Rebound Guard

Status: completed

## Context

After the backend Now lane route became local-first, iOS could still make a checked task disappear and then reappear if the native view refreshed from a stale or failed `NowData` payload before the server payload showed the row in Completed. The checkbox path cleared its optimistic state unconditionally after the route call, so a stale open-lane row could be rendered again.

## Scope

1. Keep locally completed task ids hidden from open Now lanes until the latest task-lane payload confirms the row left open lanes or appears in Completed.
2. Preserve the existing checked-then-fade behavior.
3. Have the shared store report whether the task-lane mutation succeeded so callers can distinguish accepted writes from failures.
4. Do not change the backend wire contract.

## Implementation Notes

- `TodayTab` now tracks `locallyCompletedTaskIDs` separately from the short-lived optimistic and fade animation sets.
- Open lane item lists filter locally completed ids, so stale cache refreshes cannot immediately resurrect a row after the user checks it.
- The local guard is cleared once the server task-lane payload no longer reports the id in an open lane or reports it in Completed.
- `VelClientStore.updateNowTaskLane` now returns `Bool` while remaining discardable for callers that only need fire-and-refresh behavior.

## Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift clients/apple/Apps/VeliOS/VelApp.swift docs/tickets/apple/044-ios-task-completion-rebound-guard.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-task-completion-rebound build -quiet`
