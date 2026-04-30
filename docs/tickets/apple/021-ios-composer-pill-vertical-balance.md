---
title: iOS Composer Pill Vertical Balance
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 020-ios-composer-mic-inside-pill.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The mic-inside-pill composer had the right structure, but the capsule was too shallow for the internal controls and read as vertically off-balance against the rounded ends. The whole assembly also sat slightly too low.

# Requirements

1. Make the composer pill taller.
2. Center plus, text, and mic vertically inside the rounded capsule.
3. Shift the whole composer assembly up enough to avoid bottom-heavy clipping.
4. Preserve the surface stack above the pill with a clear gap.
5. Preserve Liquid Glass grouping, fallback behavior, and voice launch behavior.

# Implementation Notes

- Increased in-pill action button sizes and text-field vertical padding.
- Increased the composer capsule vertical padding.
- Pulled the safe-area placement upward while keeping it low on the screen.
- Raised the surface stack slightly to preserve separation from the taller pill.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the vertically balanced composer pill.
