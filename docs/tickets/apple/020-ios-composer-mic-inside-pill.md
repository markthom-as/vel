---
title: iOS Composer Mic Inside Pill
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 019-ios-composer-focus-mic-and-surface-stack.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The previous pass placed the microphone as a bead attached outside the composer pill. The desired layout is tighter: the microphone belongs inside the pill at the right focus, while the three surface icons remain stacked above and separate from the composer bar.

# Requirements

1. Move the microphone action inside the composer pill.
2. Keep the surface icons stacked above the pill, not touching it.
3. Make the composer bar wider.
4. Move the whole composer assembly farther down.
5. Preserve Liquid Glass grouping, fallback behavior, stable surface order, and voice launch behavior.

# Implementation Notes

- Added the microphone back into the pill HStack as the trailing action.
- Replaced the external bead rail with a surface-only stack.
- Widened the dock and lowered the safe-area inset placement.
- Positioned the surface stack above the pill with a clear gap, aligned near the mic focus.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the mic-inside-pill composer layout.
