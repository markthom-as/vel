---
title: iOS Active Task Glass Idle Cost
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-01
depends_on:
  - 034-ios-now-header-scrim-and-active-task-pill-polish.md
labels:
  - apple
  - ios
  - now
  - performance
  - liquid-glass
---

# Context

A live sample of the simulator process showed idle work in `TimelineView`, `GlassEffectContextState`, and `ActiveTaskPillBackground`. The active task treatment was rendering a 30 fps animated glass background, which is too expensive for a row treatment that may remain on screen while scrolling.

# Scope

1. Remove the per-frame `TimelineView` from active task rows.
2. Preserve a distinct active-task visual treatment.
3. Keep reduced-motion behavior quiet.

# Implementation Notes

- Replaced the timeline-driven sine wave with a low-frequency SwiftUI state transition.
- Kept the orange liquid-glass tint, but reduced the moving opacity range.
- Disabled the pulse when Reduce Motion is enabled.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-other-errors build -quiet`
