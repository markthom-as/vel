---
title: iOS Now Header Scrim and Active Task Pill Polish
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 033-ios-now-task-tags-and-composer-spinner-polish.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The previous Now polish pass still left the top header scrim too tall. Active task rows also read too similarly to other lanes, and task tag chips sat too close to titles.

# Requirements

1. Reduce the top black header overlay so it does not extend lower under the `Vel Now` line.
2. Preserve a slight transparent-to-black gradient at the top edge.
3. Add a little more vertical space between task titles and tag chips.
4. Give active task pills their own orange visual treatment.
5. Make the active task treatment subtly breathing and compatible with Liquid Glass.

# Implementation Notes

- Shortened `SurfaceHeaderScrimBackground` into a bottom-edge black alpha gradient, moved it to a header overlay so it remains visible on a black page, and restored a short top scroll mask so content fades under the header.
- Increased task row title/tag vertical spacing.
- Added `ActiveTaskPillBackground`, using an animated orange fill with an iOS 26 Liquid Glass path and an iOS 16 fallback.
- Kept the active task checkbox/icon tint orange to reinforce the active lane without changing inactive task rows.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for header scrim height, task tag spacing, and active task styling.
