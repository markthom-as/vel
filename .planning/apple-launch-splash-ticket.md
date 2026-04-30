---
title: Vel Apple Launch Splash
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-30
labels:
  - apple
  - ios
  - launch-screen
  - assets
---

# Context

`VeliOS` still used a plain black launch screen with a centered `Vel` text label. The operator provided a portrait splash image on the desktop and asked for that image to become the app splash screen.

# Requirements

1. Use `/Users/jove/Desktop/34884437-A0B0-4DD0-B150-2E9991FEE375.png` as the iOS launch splash artwork.
2. Keep the change inside the Apple launch-screen boundary without altering app logic.
3. Reuse the shared Apple asset catalog already bundled into `VeliOS`.
4. Leave unrelated dirty worktree files untouched.

# Implementation Notes

- Added `LaunchSplash.imageset` under `clients/apple/Apps/Shared/Assets.xcassets`.
- Swapped `clients/apple/Apps/VeliOS/LaunchScreen.storyboard` from a centered text label to a full-screen `UIImageView`.
- Set the image view to `scaleAspectFill` with clipping enabled so the portrait art fills modern iPhone launch screens cleanly.

# Verification

- `ibtool --compile /tmp/vel-launchscreen-baseline.storyboardc clients/apple/Apps/VeliOS/LaunchScreen.storyboard`
- `ibtool --compile /tmp/vel-launchscreen-updated.storyboardc clients/apple/Apps/VeliOS/LaunchScreen.storyboard`
- `actool --compile /tmp/vel-launchscreen-assets --platform iphonesimulator --minimum-deployment-target 16.0 clients/apple/Apps/Shared/Assets.xcassets`
- `git diff --check -- .planning/apple-launch-splash-ticket.md clients/apple/Apps/VeliOS/LaunchScreen.storyboard clients/apple/Apps/Shared/Assets.xcassets/LaunchSplash.imageset`
