---
title: iOS Now Collapsible Compact Panels
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 007-ios-now-operating-queue-web-parity.md
labels:
  - apple
  - ios
  - now
  - polish
  - web-parity
---

# Context

The iOS Now hierarchy matches the web data model, but the first implementation still carried too much vertical weight and had duplicate disclosure affordances in places where SwiftUI `DisclosureGroup` supplied its own chevron.

# Requirements

1. All Now panels and lane sections that expand or collapse should use one visible chevron only.
2. The top iOS surface header and composer dock should be more compact while preserving the same actions.
3. The Now overview panel should be denser and collapsible.
4. Nudges should be collapsible and render as a horizontal carousel/scroll row when expanded.
5. Keep the web-parity data order intact: overview, nudges, active task, next up, inbox, backlog, completed, calendar.

# Implementation Notes

- Replaced `DisclosureGroup` usage in Now with a custom collapsible header so each section has a single chevron.
- Added collapsible state for overview, nudges, active task, next up, inbox, backlog, completed, and calendar.
- Made the Now overview panel use smaller spacing, text, radius, and padding with a collapsed summary state.
- Rendered nudge bars in a horizontal `ScrollView` + `LazyHStack`, using compact fixed-width nudge cards.
- Reduced the surface header, connection badge, composer dock, voice/capture buttons, and radial surface orbs.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Simulator screenshot for Now default viewport.
- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
