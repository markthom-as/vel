# 043 - iOS Optimistic Task Completion And Calendar Lane

Status: completed

## Context

The iOS Now checkbox waited for the backend lane update before showing completion. That made taps feel broken or laggy. The calendar section also used a separate card treatment and the backend schedule payload dropped already-ended current-day events, so the native app could not keep completed events visible and crossed out.

## Scope

1. Show a checked task immediately after tapping complete.
2. Keep the task visible briefly, then fade it out before the backend moves it to Completed.
3. Keep completed-task reopen behavior intact.
4. Render Calendar as the same collapsible lane structure as task lanes.
5. Keep ended current-day calendar events in the schedule payload and cross them out in iOS.

## Implementation Notes

- `TodayTab` tracks optimistic completed task IDs and fading task IDs separately from backend pending IDs.
- Incomplete task completion now delays the backend lane mutation until after the local check and fade animation.
- Completed-task reopen still calls the backend route immediately.
- Calendar rows now use lane-row geometry instead of `CompactPanel`.
- `veld` now keeps current-day calendar events in the schedule list instead of filtering out ended events.

## Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift crates/veld/src/services/now.rs crates/veld/src/services/now/tests.rs docs/tickets/apple/043-ios-optimistic-task-completion-and-calendar-lane.md`
- `cargo test -p veld now::tests::get_now_keeps_completed_current_day_calendar_events`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-optimistic-calendar-lane build -quiet`
