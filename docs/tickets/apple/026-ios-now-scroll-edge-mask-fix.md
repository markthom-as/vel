---
title: iOS Now Scroll Edge Mask Fix
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 025-ios-now-fades-composer-drag-and-floating-nudges.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The first scroll fade pass used translucent overlays. That softened the content but still allowed scrolled cards and rows to be visible behind the top header and bottom composer chrome.

# Requirements

1. Fade scroll content by alpha masking, not by tinting over it.
2. Prevent content from reading behind the top Vel header while scrolling.
3. Prevent content from reading behind the bottom composer while scrolling.
4. Keep the floating nudge carousel and composer interactions from the previous ticket.

# Implementation Notes

- Replaced the scroll fade overlay with a `ScrollEdgeContentMask`.
- Increased the bottom mask depth and added a fully transparent composer zone below the fade.
- Strengthened the header scrim behind the safe-area header.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for scroll edge masking.
