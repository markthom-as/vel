---
title: iOS Liquid Glass Composer Tabs
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 012-ios-now-collapsible-compact-panels.md
labels:
  - apple
  - ios
  - now
  - polish
  - liquid-glass
---

# Context

The compact iOS composer bar had Liquid Glass on the capsule, but the surface tab icons still read as a separate cluster appended to the right edge. The target interaction is a single glass control where the composer and tab orbs visually merge, with the tabs fanned radially from the right end.

# Requirements

1. Treat the composer capsule and surface tab icons as one Liquid Glass grouping on iOS 26+.
2. Preserve fallback material styling on earlier iOS versions.
3. Keep the tab order stable: Now, Threads, System.
4. Fan the tab icons radially from the right end of the composer bar.
5. Keep capture and voice actions inside the composer, with voice remaining a first-class action.

# Implementation Notes

- Wrapped the dock in a shared `GlassEffectContainer` so the composer capsule, capture button, voice button, and surface orbs participate in one glass grouping.
- Moved the surface orbs into an overlay on the right end of the composer bar instead of consuming regular HStack space.
- Added shared glass IDs for the composer base, capture action, voice action, and surface orbs.
- Increased orb fan spacing and retained fixed offsets so active selection changes size/color without reordering the tabs.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
