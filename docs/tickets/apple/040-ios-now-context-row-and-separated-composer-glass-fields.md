---
title: iOS Now Context Row and Separated Composer Glass Fields
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 037-ios-task-badge-placement-and-completion-toggle.md
labels:
  - apple
  - ios
  - now
  - composer
---

# Context

The Now surface top context and bottom composer need one more pass toward the compact web hierarchy. Date, place, and device context should sit above the next calendar item. The bottom composer should read as separate liquid-glass fields rather than one merged pill with side buttons embedded inside it.

# Requirements

1. Add a compact top metadata row above the next calendar item with weekday/date, location, and device separated by separators.
2. Prefer the next calendar event location; fall back to the current timezone city when no event location is available.
3. Split the composer into separate plus, text-entry, and mic glass fields.
4. Keep composer button icons orange, including the mic and surface rail icons.

# Implementation Notes

- The date uses the Now payload `computed_at` timestamp formatted in the Now payload timezone.
- The device label uses the effective authority label when available, falling back to the Now mesh authority label and then `iPhone`.
- The text field now owns its own glass capsule while the side buttons remain independent glass circles.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/040-ios-now-context-row-and-separated-composer-glass-fields.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-context-composer-fields build -quiet`
- Simulator screenshot after installing the built app.
