---
title: iOS Now Floating Overview and Calendar Summary
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 027-ios-now-bottom-mask-and-surface-rail-alignment.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The Now overview still read like a card at the top of the screen, while adjacent sections had moved toward floating content. It also repeated the computed Now timestamp where the mobile hierarchy should instead show the next calendar item. The top scroll/header fade also extended slightly too far down into the first content.

# Requirements

1. Make the top Now overview read as floating content, not a filled card.
2. Do not show the computed Now time in the top overview.
3. Show the upcoming calendar event as `Next: <event> · <time>`.
4. Use the same `Next:` and time-separator pattern for the first calendar row.
5. Shorten the top scroll/header fade so it does not dim content as far down the screen.

# Implementation Notes

- Removed the overview panel fill and border while preserving the collapsible header, status pills, and task progress.
- Replaced the timestamp/calendar pair with a compact next-event line.
- Added a Now-local calendar time formatter so top summary and calendar rows show time-only values.
- Reduced the top scroll mask from 52pt to 36pt and shortened the header scrim.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the Now floating overview and top fade.
