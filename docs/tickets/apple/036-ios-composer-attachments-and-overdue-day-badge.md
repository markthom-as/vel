---
title: iOS Composer Attachments and Overdue Day Badge
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 035-ios-now-scroll-gated-header-fade-and-overdue-color.md
labels:
  - apple
  - ios
  - now
  - composer
---

# Context

The Now task rows still used a bulky overdue treatment, and the floating composer plus action opened the capture sheet directly instead of the web-style attachment menu. The composer text entry also looked blurred because the input field reused translucent material over the already-glass dock.

# Requirements

1. Render overdue task due treatment as a compact red clock plus day count.
2. Keep the composer text field visually clear over the liquid-glass dock.
3. Make the left plus action open a compact popover with capture, photo library, camera, and file picker actions.
4. Add the required camera usage string for the iOS camera picker.

# Implementation Notes

- Added overdue day calculation from `due_at` or `deadline`, falling back to `0d` when no date is present.
- Replaced the task-row overdue chip with a red clock label such as `3d`.
- Added a SwiftUI attachment popover that stages photo library, camera, and file picker selections as composer attachment drafts.
- Kept composer attachment submission metadata-only until a durable binary-upload contract exists.
- Changed the text field fill and composer base to plain dark capsules so the input text does not sit under another blur layer.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift clients/apple/Apps/VeliOS/Info.plist docs/tickets/apple/036-ios-composer-attachments-and-overdue-day-badge.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-composer-attachments build -quiet`
- Simulator screenshot after installing the built app.
