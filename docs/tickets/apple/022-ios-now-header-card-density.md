---
title: iOS Now Header and Card Density
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 021-ios-composer-pill-vertical-balance.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The iOS Now surface has the right hierarchy, but the top Vel header, Now overview card, and Nudges card use too much vertical space for the amount of information shown. This pushes task lanes lower than the mobile web hierarchy and makes the first viewport feel heavier than it should.

# Requirements

1. Make the Vel surface header more vertically compact while preserving the single-line Vel / surface / connection status hierarchy.
2. Make the Now overview card more space-efficient without removing status, calendar, or task-completion information.
3. Make the Nudges card and carousel cards shorter while preserving the collapsible section and nudge actions.
4. Keep changes scoped to layout density and visual balance.
5. Preserve existing data flow and actions.

# Implementation Notes

- Reduced safe-area header padding and compacted the connection badge.
- Combined the Now timestamp and calendar label into one fitting row.
- Reduced Now card padding, status pill padding, and progress bar height.
- Reduced CompactPanel padding and shortened nudge carousel cards.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for header/card density.
