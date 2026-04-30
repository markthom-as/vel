---
title: iOS Composer Inactive Orb Alignment
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 014-ios-composer-ellipse-focus-layout.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The shortened Liquid Glass composer moved closer to the sketch, but the two non-active tab orbs still sat too far left of the ellipse focus. They should read as a radial cluster around the right end rather than a spread across the bar.

# Requirements

1. Keep the active Now orb anchored at the right-focus cluster.
2. Push the Threads and System orbs to the right.
3. Preserve tab order and selection behavior.
4. Keep the composer, capture action, and tab orbs in the same Liquid Glass grouping.

# Implementation Notes

- Adjusted only the radial offsets for `Threads` and `System`.
- Left the active Now focus offset unchanged.
- Preserved the shared `GlassEffectContainer`, stable surface ordering, and non-glass fallback.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the corrected right-shifted inactive orbs.
