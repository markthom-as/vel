---
title: Native Apple Surface Cleanup Ticket Pack
status: planned
owner: staff-eng
type: implementation-ticket-pack
priority: high
created: 2026-04-29
labels:
  - apple
  - ios
  - ui
  - swiftui
---

# Native Apple Surface Cleanup Ticket Pack

This pack owns native iOS/iPadOS UI cleanup after phone companion pairing made data flow again. It is scoped to Apple client presentation, navigation, interaction ergonomics, and visual verification. Backend contracts should remain unchanged unless a ticket explicitly calls out a missing Apple read route.

The target is parity of information architecture with the web surface while using Apple-native interaction patterns:

- first-class surfaces remain `Now`, `Threads`, and `System`
- the native app should reuse web concepts such as shared surface state, message composer, object rows, metric strips, and system subsection navigation
- SwiftUI should use native navigation, sheets, focus, keyboard toolbar, Dynamic Type, safe areas, and accessibility instead of browser-specific layout behavior

# Current Audit Findings

Evidence inspected:

- `clients/apple/Apps/VeliOS/ContentView.swift` is more than 7,600 lines and mixes shell navigation, Now, Threads, System, capture, voice, settings, pairing, rendering helpers, and local parsers in one file.
- `ConnectionSummaryRow` is still rendered in multiple places, including Threads and System, while `SurfaceHeroHeader` also renders the same connection state.
- The Now screen has nested cards and repeated headings (`Now` hero plus `Now` section) and uses horizontal chip strips for summary/filter content that can truncate on iPhone.
- The Threads surface renders runtime, conversation list, active thread, messages, composer, continuity, recent activity, and recent messages as stacked cards instead of the web-like list/detail/composer flow.
- The Threads composer and several settings/voice/capture inputs use `TextEditor` or multiline `TextField` without a consistent keyboard dismissal affordance.
- The System surface has useful subsection state, but compact iPhone navigation still depends on multiple horizontal scroll strips and deep diagnostic sections that compete with pairing/status tasks.
- The bottom tab bar can cover lower content because individual screens manually pad scroll views instead of using one shared safe-area/content-inset contract.
- Web already has clearer target seams in `clients/web/src/core/`, `clients/web/src/views/now/`, `clients/web/src/views/threads/`, and `clients/web/src/views/system/`.

# Tickets

1. [001 - iOS Surface Architecture And Shared Chrome](001-ios-surface-architecture-and-shared-chrome.md)
2. [002 - iOS Now Surface Web Parity And Scroll Polish](002-ios-now-surface-web-parity-and-scroll-polish.md)
3. [003 - iOS Threads Composer And Keyboard Ergonomics](003-ios-threads-composer-and-keyboard-ergonomics.md)
4. [004 - iOS System Pairing And Settings Information Architecture](004-ios-system-pairing-and-settings-information-architecture.md)
5. [005 - iOS Real Device Visual Verification Matrix](005-ios-real-device-visual-verification-matrix.md)
6. [006 - iOS Feedback Outstanding Web Parity Audit](006-ios-feedback-outstanding-web-parity-audit.md)
7. [007 - iOS Now Operating Queue Web Parity](007-ios-now-operating-queue-web-parity.md)
8. [008 - iOS Floating Composer Liquid Glass Interaction](008-ios-floating-composer-liquid-glass-interaction.md)
9. [009 - iOS Threads Compact Workspace Parity](009-ios-threads-compact-workspace-parity.md)
10. [010 - iOS System Native Settings Tree](010-ios-system-native-settings-tree.md)
11. [011 - iOS Live Route State And Refresh Truth](011-ios-live-route-state-and-refresh-truth.md)

# Wake And Sleep Integration Tickets

These tickets capture the next bounded Apple wake/sleep work. They are intentionally framed around Vel-owned platform hooks and backend-owned current-day truth, not private or unsupported control of Apple Clock, Sleep Schedule, or Sleep Focus.

1. [053 - iOS AlarmKit Wake Loop](053-ios-alarmkit-wake-loop.md)
2. [054 - iOS Bedtime Wind Down Loop](054-ios-bedtime-wind-down-loop.md)
3. [055 - Sleep Boundary Signal Contract](055-sleep-boundary-signal-contract.md)
4. [056 - Wake Good Morning Briefing](056-wake-good-morning-briefing.md)

# Recommended Execution Order

1. Use `006` as the current feedback audit and do not treat partial notes in `001` through `005` as completion.
2. Land enough of `001` to extract shared shell/core pieces before broad screen rewrites.
3. Run `007`, `008`, `009`, `010`, and `011` as separate slices with disjoint write scopes where possible:
   - `007`: Now surface and operating queue
   - `008`: shared composer dock and orb interaction
   - `009`: Threads workspace
   - `010`: System settings tree
   - `011`: route/live/cached truth
4. Keep `005` open as the visual proof gate while each implementation ticket contributes screenshots.

# Shared Acceptance Bar

- Native Apple surfaces match the web information architecture: `Now`, `Threads`, and `System` remain the only first-class app destinations.
- UI state comes from published store state, not fresh UI-local cache reads.
- Repeated connection, route, status, and section chrome are centralized.
- No primary label, chip, button, composer, or route string is cut off in a way that hides required action or state.
- Text entry screens provide predictable keyboard dismissal.
- Verification includes iPhone screenshots from Xcode Devices and at least one iPad/split-view check when affected.
