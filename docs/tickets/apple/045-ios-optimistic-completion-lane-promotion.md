# 045 - iOS Optimistic Completion Lane Promotion

Status: completed

## Context

The first iOS rebound guard hid locally completed ids from open lanes until the backend task-lane payload caught up. That stopped checked rows from reappearing, but it made completion look like deletion: the task left the visible lane without being represented in another lane.

Optimistic completion should preserve the lane model. A task may leave `NEXT UP`, `INBOX`, or `BACKLOG`, but it must immediately be represented in `COMPLETED` until the backend response confirms the final lane state.

## Scope

1. Keep the task visible in its source lane during the initial checked/fade animation.
2. Promote the task into the Completed lane locally after the fade, before backend confirmation.
3. Expand Completed when the local promotion happens so the task does not appear to vanish into a collapsed section.
4. Clear the local promoted item once the backend lane payload confirms it left open lanes or is present in Completed.

## Implementation Notes

- `TodayTab` now tracks promoted local completion snapshots, not just ids.
- Open lanes filter only the promoted local ids. Short-lived checked/fading ids no longer remove a row from its current lane.
- Completed lane rows prepend promoted local snapshots until server data catches up.
- Reopening a locally promoted row clears the local snapshot before sending the `next_up` lane mutation.

## Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/045-ios-optimistic-completion-lane-promotion.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-optimistic-lane-promotion build -quiet`
