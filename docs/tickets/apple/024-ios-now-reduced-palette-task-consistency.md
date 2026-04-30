---
title: iOS Now Reduced Palette and Task Consistency
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 023-ios-now-apple-guideline-polish.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The Now surface now follows the target layout, but its task/status/nudge styling still uses too many accent colors. The result reads less like native iOS and makes task lanes feel like different component families.

# Requirements

1. Reduce the Now page palette to brand orange plus system neutrals.
2. Remove lane-specific task row colors and backgrounds.
3. Keep completion state visible without introducing a separate green task style.
4. Normalize nudge action colors so actions do not add blue, green, or purple accents.
5. Preserve layout, data flow, and all task/nudge actions.

# Implementation Notes

- Made task rows share the same background, title weight, icon tint, and shape across lanes.
- Kept completed tasks distinguishable through checkmark icon and strikethrough only.
- Normalized status pills and nudge action pills to system neutral/brand-orange treatment.
- Kept brand orange for the Now card, primary progress, and section emphasis.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for reduced palette and consistent tasks.
