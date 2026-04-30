---
title: iOS Composer Orb 11 To 4 Arc
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 016-ios-composer-orb-radial-spacing.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The composer tab orbs used a 12:00-to-6:00 right-arc distribution with space around the orbs. The next visual trial is an 11:00-to-4:00 arc so the cluster leans upward and right instead of occupying the full vertical side of the focus.

# Requirements

1. Keep a shared focus point and radius for all surface orb centers.
2. Use a space-around distribution across an 11:00-to-4:00 arc.
3. Preserve the stable surface order: Now, Threads, System.
4. Preserve selection behavior, Liquid Glass grouping, and non-glass fallback.

# Implementation Notes

- Replaced fixed side-point offsets with clock-angle math.
- Set the arc bounds to 11:00 (`120` degrees) and 4:00 (`-30` degrees).
- Placed each surface at the center of its arc segment, matching space-around semantics rather than endpoint placement.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the 11:00-to-4:00 arc trial.
