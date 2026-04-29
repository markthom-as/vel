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

# Recommended Execution Order

1. Land `001` first so duplicated chrome and file structure are cleaned before screen-specific work.
2. Run `002`, `003`, and `004` in parallel after `001`; their write scopes should stay disjoint.
3. Run `005` last as the visual proof gate, or keep it open while each implementation ticket contributes screenshots.

# Shared Acceptance Bar

- Native Apple surfaces match the web information architecture: `Now`, `Threads`, and `System` remain the only first-class app destinations.
- UI state comes from published store state, not fresh UI-local cache reads.
- Repeated connection, route, status, and section chrome are centralized.
- No primary label, chip, button, composer, or route string is cut off in a way that hides required action or state.
- Text entry screens provide predictable keyboard dismissal.
- Verification includes iPhone screenshots from Xcode Devices and at least one iPad/split-view check when affected.
