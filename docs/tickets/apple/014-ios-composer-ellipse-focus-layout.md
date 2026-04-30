---
title: iOS Composer Ellipse Focus Layout
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 013-ios-liquid-glass-composer-tabs.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The first Liquid Glass composer pass still looked like a full-width tab dock with glass orbs attached to it. The target sketch is a shorter composer ellipse, with the three tab orbs distributed around the right focus of that ellipse.

# Requirements

1. Shorten the composer pill so it no longer spans the screen like a tab bar.
2. Keep the three surface orbs radially grouped around the pill's right focus.
3. Preserve the stable order: Now, Threads, System.
4. Remove the visible microphone action for now while duplex voice behavior is still unsettled.
5. Preserve the non-glass fallback for older iOS versions.

# Implementation Notes

- Set a fixed compact dock width for iPhone instead of allowing the composer to fill nearly the full safe-area width.
- Reduced trailing spacer inside the pill so the right-side focus sits closer to the composer end.
- Repositioned Now, Threads, and System around a shared right-side focus with balanced above-left, below-left, and focus-adjacent offsets.
- Kept the previous shared namespace and `GlassEffectContainer` so the dock and orbs still visually merge.
- Removed the microphone button from the composer bar for now; voice remains available from the existing voice surface, but not as a dock action.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the corrected compact ellipse-focus dock.
