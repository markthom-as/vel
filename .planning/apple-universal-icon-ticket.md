---
title: Vel Apple Universal Icon
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-30
labels:
  - apple
  - ios
  - macos
  - watchos
  - assets
---

# Context

Vel's Apple targets were configured to use `AppIcon`, but the project did not track a shared asset catalog for `VeliOS`, `VelWatch`, and `VelMac`. The operator provided a desktop `Vel.icon` asset that should become the shared visual identity for the Apple clients.

# Requirements

1. Use the desktop `Vel.icon` artwork as the single source for Vel's Apple app icon.
2. Ship one shared asset catalog that works for iPhone, Apple Watch, and Mac targets.
3. Wire the shared catalog into `VeliOS`, `VelWatch`, and `VelMac` without changing backend or UI logic.
4. Leave unrelated dirty workspace files untouched.

# Implementation Notes

- Added `clients/apple/Apps/Shared/Assets.xcassets` with a shared `AppIcon.appiconset` and `AccentColor.colorset`.
- Generated the full cross-platform PNG matrix from `/Users/jove/Desktop/Vel.icon/Assets/5D112646-5506-4BB7-9424-B19D0E9DC85E.png`.
- Added the shared asset catalog to the Xcode project resources for `VeliOS`, `VelWatch`, and `VelMac`.
- Enabled `AppIcon` and `AccentColor` build settings for the watch target so all three app targets use the same asset catalog contract.

# Verification

- Scratch `actool` validation passed for the generated `AppIcon.appiconset` against `iphoneos`, `watchos`, and `macosx`.
- `xcrun actool --compile /tmp/vel-icon-ios --platform iphoneos --minimum-deployment-target 16.0 --app-icon AppIcon --output-partial-info-plist /tmp/vel-icon-ios.plist clients/apple/Apps/Shared/Assets.xcassets`
- `xcrun actool --compile /tmp/vel-icon-watch --platform watchos --minimum-deployment-target 9.0 --app-icon AppIcon --output-partial-info-plist /tmp/vel-icon-watch.plist clients/apple/Apps/Shared/Assets.xcassets`
- `xcrun actool --compile /tmp/vel-icon-mac --platform macosx --minimum-deployment-target 13.0 --app-icon AppIcon --output-partial-info-plist /tmp/vel-icon-mac.plist clients/apple/Apps/Shared/Assets.xcassets`
- `make apple-build` still fails on a pre-existing Swift concurrency issue in `clients/apple/Apps/VeliOS/ContentView.swift`; the failure is outside this icon slice.
