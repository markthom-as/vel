---
title: iOS Now Apple Guideline Polish
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 022-ios-now-header-card-density.md
labels:
  - apple
  - ios
  - now
  - polish
  - accessibility
---

# Context

The Now surface now has the desired hierarchy and tighter density, but several controls still read as custom web chrome instead of native iOS UI. The layout should stay recognizable while aligning better with Apple guidance around touch targets, system typography, safe-area alignment, truncation, and accessible controls.

# Requirements

1. Preserve the existing Now header, Now card, Nudges carousel, task lanes, and floating composer layout.
2. Keep visible density close to the current version while giving primary row controls a 44 pt hit region and compact header/action controls a larger, more comfortable target.
3. Use system typography and native control affordances where practical.
4. Improve task rows so checkbox/thread controls are easier to tap and row text wraps predictably.
5. Improve nudge actions so they are more native, readable, and accessible without expanding the card hierarchy.

# Implementation Notes

- Added shared touch-target constants for primary row controls and compact controls.
- Gave collapsible headers, task checkboxes, thread buttons, nudge actions, and the top connection badge more comfortable target sizing.
- Tuned task row typography and row padding toward native grouped-list proportions.
- Kept the same data flow, hierarchy, and composer layout.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for Apple-guideline polish.
