---
title: iOS Now Nudge and Active Empty Polish
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 031-ios-now-nudge-cards-without-internal-scroll.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

After removing internal nudge scrolling, the nudge section still had a mixed-case header, action buttons sat too high in cards, and Active Tasks rendered a redundant `NONE` placeholder when no active task existed.

# Requirements

1. Make the nudge section collapsible header all-caps to match task lane headers.
2. Bottom-right align nudge action buttons within each nudge card.
3. Use slightly less rounded nudge action buttons than capsules.
4. Remove extra bottom padding from the nudge section.
5. Do not render `NONE` under Active Tasks when there are no active tasks.

# Implementation Notes

- Changed the nudge section title to `NUDGES`.
- Added flexible spacing above nudge action controls and aligned the action row to the trailing edge.
- Replaced capsule nudge action buttons with continuous rounded rectangles.
- Removed the nudge section vertical padding.
- Suppressed the Active Tasks empty placeholder while keeping the collapsible lane header.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for nudge card alignment and Active Tasks empty state.
