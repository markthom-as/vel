---
title: iOS Now Bottom Mask and Surface Rail Alignment
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 026-ios-now-scroll-edge-mask-fix.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The first scroll-edge mask fix removed readable content behind the bottom composer, but the bottom fade climbed too high into the task list. The composer surface rail also regressed because its wider label hit area was center-aligned, shifting the visible icons left of the composer focus.

# Requirements

1. Keep the existing composer pill geometry and placement unchanged.
2. Shorten the bottom scroll mask so the fade stays near the composer.
3. Preserve the wider surface-rail interaction area used for long-press labels.
4. Align the visible surface icons to the rail's trailing edge so the rail sits over the composer right focus again.

# Implementation Notes

- Reduced the Now scroll bottom mask height from 220pt to 96pt.
- Reduced the fully transparent composer exclusion zone from 132pt to 36pt.
- Kept the 128pt rail layout area, but changed its frame alignment to trailing so the visible button stack no longer centers inside that expanded area.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for Now bottom mask and composer surface rail alignment.
