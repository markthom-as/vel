---
title: iOS Composer Focus Mic And Surface Stack
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 018-ios-composer-bead-rail.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The bead rail improved the radial trials, but it still attached all four controls as one vertical chain. The desired layout is more specific: widen and lower the composer, put the microphone at the right focus of the composer ellipse, and place the three navigation beads above the composer with a clear gap.

# Requirements

1. Make the composer pill wider.
2. Move the composer lower in the bottom safe-area inset.
3. Put the microphone bead at the right focus of the composer pill.
4. Stack Now, Threads, and System above the composer without touching it.
5. Preserve Liquid Glass grouping, fallback behavior, stable surface order, and voice opening behavior.

# Implementation Notes

- Increased the composer dock width.
- Nudged the dock downward with bottom inset and offset tuning.
- Split the previous bead rail into a focus microphone bead plus a separate surface stack.
- Added spacing between surface beads and positioned the surface stack above the pill with a gap.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the focus microphone plus separated surface stack layout.
