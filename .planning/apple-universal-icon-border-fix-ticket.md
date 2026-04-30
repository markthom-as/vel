---
title: Vel Apple Icon Full-Bleed Fix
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

The first shared Apple icon pass used the raw square PNG exported from the desktop `Vel.icon` bundle. That image already contained an inset rounded-square tile with black margins, so iOS and macOS applied their own icon masking on top of a pre-rounded source and exposed a visible black border.

# Requirements

1. Remove the inset black border from the shared Apple app icon.
2. Keep the same Vel artwork while making the icon full-bleed to the platform mask.
3. Regenerate the shared icon matrix for the existing Apple asset catalog.
4. Leave unrelated dirty worktree files untouched.

# Implementation Notes

- Cropped the raw desktop icon layer from `(70, 70)` to `(1184, 1184)` and rescaled it back to the square master size before regenerating all shared app-icon PNGs.
- Reused the existing `clients/apple/Apps/Shared/Assets.xcassets/AppIcon.appiconset` contract and only replaced the rendered image payloads.

# Verification

- `xcrun actool --compile /tmp/vel-icon-ios-fix --platform iphoneos --minimum-deployment-target 16.0 --app-icon AppIcon --output-partial-info-plist /tmp/vel-icon-ios-fix.plist clients/apple/Apps/Shared/Assets.xcassets`
- `xcrun actool --compile /tmp/vel-icon-watch-fix --platform watchos --minimum-deployment-target 9.0 --app-icon AppIcon --output-partial-info-plist /tmp/vel-icon-watch-fix.plist clients/apple/Apps/Shared/Assets.xcassets`
- `xcrun actool --compile /tmp/vel-icon-mac-fix --platform macosx --minimum-deployment-target 13.0 --app-icon AppIcon --output-partial-info-plist /tmp/vel-icon-mac-fix.plist clients/apple/Apps/Shared/Assets.xcassets`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VelWatch -configuration Debug -destination 'generic/platform=watchOS Simulator' build`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VelMac -configuration Debug -destination 'generic/platform=macOS' build`
