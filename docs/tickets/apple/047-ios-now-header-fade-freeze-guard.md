---
title: iOS Now Header Fade Freeze Guard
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
  - performance
---

# Context

The iOS simulator and occasional device runs were freezing while the Now surface was visible. A live sample of the running `VeliOS` process showed the app near full CPU with the main thread in SwiftUI layout work, including `LazySubviewPlacements`, `GeometryReader.Child.updateValue`, `PreferenceKey.reduce`, `GlassEffectView`, and `TodayTab.body` around the scroll-gated header fade marker.

# Scope

1. Stop repeated unchanged header fade preference values from mutating SwiftUI state.
2. Keep the existing scroll-gated header fade behavior.
3. Avoid animating inside the preference feedback path that participates in layout.
4. Verify the app builds and that a relaunched simulator process no longer immediately spins at full CPU.

# Implementation Notes

- Added idempotency guards to the Now tab's local header fade preference listener.
- Added the same guard to the shared surface wrapper that consumes the propagated fade state.
- Removed the implicit animation from both preference listeners so scroll geometry updates do not schedule animated layout invalidations.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-scroll-freeze-guard build -quiet`
- Relaunched `VeliOS` in the simulator after installing the rebuilt app.
- Before the fix, the stale simulator app process had been running for nearly an hour at ~100% CPU with a 1.0 GB physical footprint.
- After relaunching the rebuilt app, the process did not return to the hard 100% CPU spin; a follow-up sample no longer showed the Now header fade preference path as the dominant app frame.
