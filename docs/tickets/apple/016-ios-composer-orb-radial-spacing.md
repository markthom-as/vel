---
title: iOS Composer Orb Radial Spacing
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 015-ios-composer-inactive-orb-alignment.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The inactive composer tab orbs were pushed right, but the radial spacing was still hand-tuned. The target geometry is a clear right-focus radial distribution: equal distance from the focus when the icons are small, distributed with space around the orbs across the 12:00-to-6:00 arc.

# Requirements

1. Use a shared right-focus point for composer tab orb offsets.
2. Place the three surface orbs evenly inside the 12:00-to-6:00 arc, leaving breathing room at the endpoints.
3. Keep each small orb equidistant from the focus.
4. Preserve stable tab order and selection behavior.
5. Keep the Liquid Glass grouping and non-glass fallback intact.

# Implementation Notes

- Replaced independent hard-coded offsets with `focusX` and `radius` constants.
- Increased the radial spacing and cluster frame so the small orbs have clearer space around the right focus.
- Positioned Now and System around the upper/lower right arc using equal-angle side points, with Threads centered at the right focus radius.
- Kept the existing active-size behavior, glass IDs, animation, and surface ordering.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the equal-radius 12-to-6 space-around orb layout.
