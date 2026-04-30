---
title: iOS Now Scroll-Gated Header Fade and Overdue Color
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 034-ios-now-header-scrim-and-active-task-pill-polish.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The header fade should not appear while the Now view is docked at the top; it should only activate after scroll content begins moving under the header. The pull-to-refresh spinner should use Vel orange, and overdue badges need a distinct color from orange so they do not collide with active/project treatment.

# Requirements

1. Disable the top header fade and top content mask when the Now scroll view is docked at the top.
2. Activate the header fade and top content mask only after the Now content scrolls underneath the header.
3. Tint the top loading spinner Vel orange.
4. Move overdue badges away from orange.

# Implementation Notes

- Added a small scroll offset marker at the top of the Now scroll view.
- Passed the scroll-gated fade state up through a SwiftUI preference key so the shared surface header only draws its bottom fade while content is scrolled, and resets the fade when changing surfaces.
- Applied Vel orange tint to the Now scroll view for the refresh indicator.
- Changed overdue header/task due chips to red while keeping active task orange.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshots at top and after scroll for header fade behavior.
