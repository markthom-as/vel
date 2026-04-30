---
title: iOS Composer Bead Rail
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 017-ios-composer-orb-11-to-4-arc.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The radial composer orb trials still looked busy because the active surface orb changed size and the fanned geometry competed with dense task content behind the dock. The next trial is a simpler bead rail: a compact vertical stack attached to the right edge of the composer.

# Requirements

1. Replace the radial surface orb arc with a vertical bead rail.
2. Add microphone as a bead in the rail.
3. Preserve stable surface order: Now, Threads, System.
4. Keep the composer, capture action, microphone bead, and surface beads in one Liquid Glass grouping on iOS 26+.
5. Preserve non-glass fallback behavior.

# Implementation Notes

- Replaced radial offset math with a `ComposerBeadRail`.
- Added the microphone as the top bead and restored the dock voice action callback.
- Kept surface beads in stable Now, Threads, System order.
- Reduced active surface size contrast so the rail reads as a controlled bead stack rather than a fanned cluster.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the bead rail composer trial.
