---
title: iOS Widget Extension XPC Fault Remediation
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-30
labels:
  - apple
  - ios
  - widget
  - stability
---

# Context

Simulator logs repeatedly reported `VelWidgetExtension` `XPC_MISUSE_FAULT` / `XPC_EXIT_REASON_FAULT` diagnostics while the main iOS app was being launched. The widget extension is currently a scaffold surface; its Live Activity/Dynamic Island member is not wired to shipped app behavior yet.

# Scope

1. Keep the widget source target in the repo for future work.
2. Remove the unused Live Activity/Dynamic Island scaffold from the widget bundle for now.
3. Stop embedding the scaffold widget extension in the iOS app while stabilizing the main iOS runtime.
4. Verify the iOS app still builds and inspect simulator logs after launch.

# Implementation Notes

- Removed the unused `ActivityKit` import.
- Removed the scaffold `ActivityAttributes` and `ActivityConfiguration` from `VelWidgetBundle.swift`.
- Kept the static `WidgetKit` status widget source in place, but removed the widget extension from the `VeliOS` app embed phase and target dependency list.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-widget-xpc build -quiet`
- Relaunched `VeliOS` in the simulator after installing the rebuilt app.
- Recent `VeliOS` / `VelWidgetExtension` error/fault logs showed no `VelWidgetExtension` XPC fault after removing the widget extension from the app embed phase.
