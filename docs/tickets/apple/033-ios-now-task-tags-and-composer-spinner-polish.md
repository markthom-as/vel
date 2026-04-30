---
title: iOS Now Task Tags and Composer Spinner Polish
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 032-ios-now-nudge-and-active-empty-polish.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The Now screen task rows still exposed backend-oriented metadata (`Commitment`, lane state such as `Next Up`) and kept due state inside the tag line. The top header scrim also extended too far down, and the composer rail showed a redundant orange sync spinner near the surface pills.

# Requirements

1. Keep the top header scrim compact while preserving a subtle transparent-to-black fade.
2. Remove task kind and current lane labels from the task tag section.
3. Keep task tags in a single horizontal line.
4. Show each task due label in the row's upper-right area.
5. Color-code task project labels.
6. Remove the orange loading spinner beside the bottom surface pills.

# Implementation Notes

- Tightened `SurfaceHeaderScrimBackground` height and inverted it into a compact transparent-to-background fade.
- Split task row metadata into a project chip plus horizontal tag chips.
- Moved due/deadline/overdue status into a compact upper-right chip.
- Removed the composer surface-stack `ProgressView`; sync status remains represented by the top header badge animation.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for task metadata, due chip placement, top scrim, and bottom surface pills.
