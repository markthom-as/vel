---
title: iOS Now Fades Composer Drag and Floating Nudges
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 024-ios-now-reduced-palette-task-consistency.md
labels:
  - apple
  - ios
  - now
  - polish
  - composer
---

# Context

The Now surface needs three final interaction/visual affordances to match the intended mobile feel: content should fade under the top and bottom chrome, composer tab icons should reveal labels while being dragged, and nudges should float instead of sitting inside a full card.

# Requirements

1. Add top and bottom scroll fade gradients on the Now page.
2. Preserve the composer layout while allowing press-and-hold on the surface icons to reveal labels on an ease curve.
3. While the surface icon stack is held, vertical dragging should change tabs using the existing Now / Threads / System order.
4. Move Nudges out of the `CompactPanel` card treatment and make the carousel feel floating.
5. Add horizontal edge hints around Nudges so offscreen content is visually implied.
6. Preserve existing nudge data/actions and composer capture/voice behavior.

# Implementation Notes

- Added a reusable scroll edge fade overlay.
- Reworked `ComposerSurfaceStack` with hold state, animated labels, and vertical drag selection.
- Changed Nudges to an unframed section with fading carousel edges.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for fades, floating nudges, and composer stack.
