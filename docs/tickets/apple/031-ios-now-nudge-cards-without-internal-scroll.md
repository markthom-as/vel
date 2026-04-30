---
title: iOS Now Nudge Cards Without Internal Scroll
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 030-ios-now-remove-overview-panel-header.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The Now nudge section used a nested horizontal carousel, and each nudge card also used a nested horizontal scroll for action buttons. This made the screen harder to scroll predictably. Nudge cards also displayed a visible kind label such as `Nudge`, adding text noise inside each card.

# Requirements

1. Remove nested scrolling from the nudge section.
2. Remove nested scrolling from nudge card actions.
3. Render nudge cards in the main Now vertical scroll.
4. Replace visible nudge kind labels with icon-only indicators.
5. Preserve nudge actions and accessibility labels.

# Implementation Notes

- Replaced the nudge carousel with a vertical stack of full-width compact nudge cards.
- Replaced the action button scroll view with `ViewThatFits`, using a horizontal row when it fits and a vertical stack otherwise.
- Added `nowBarKindIcon` for icon-only nudge kind indicators.
- Removed the now-unused horizontal carousel edge hint modifier.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for non-scrolling nudge cards and icon-only nudge kind indicators.
