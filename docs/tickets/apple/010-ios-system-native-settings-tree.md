---
title: iOS System Native Settings Tree
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 004-ios-system-pairing-and-settings-information-architecture.md
  - 006-ios-feedback-outstanding-web-parity-audit.md
labels:
  - apple
  - ios
  - system
  - settings
---

# Context

The native System screen has some cleanup, but it still needs to become a native settings tree rather than a compacted diagnostics page. The web System surface has a clear model:

- grouped navigation
- subsection content
- status/stats summary
- pairing and route flows as task-focused sections
- diagnostics and developer controls as lower-priority navigation

Native iOS should express this as grouped `List`/`Form`, `NavigationStack`, disclosure sections, copy affordances, confirmation dialogs, and keyboard-safe text entry.

# Ownership

- `clients/apple/Apps/VeliOS/Views/System/`: final home for System navigation, pairing, routes, integrations, diagnostics, and preferences.
- `clients/apple/Apps/VeliOS/Views/Core/`: shared setting rows, copy rows, confirmation helpers, status badges.
- `clients/apple/Apps/VeliOS/ContentView.swift`: temporary write scope until extraction lands.

# Requirements

1. Native hierarchy:
   - System overview
   - Pairing and linked nodes
   - Routes and live host selection
   - Integrations and accounts
   - Runtime/diagnostics
   - Preferences/accessibility/developer controls
2. Pairing section:
   - this phone identity
   - trusted desktop authority
   - granted scopes
   - QR/manual key entry
   - linked nodes
   - revoke/unpair with confirmation dialog
3. Routes section:
   - active route
   - route candidates
   - last successful route
   - stale/cached route state
   - copyable long URL rows
4. Diagnostics:
   - raw IDs, route attempts, embedded bridge symbols, and connect/runtime streams stay behind disclosure or developer mode
   - default System screen should not lead with debug dumps
5. Text entry:
   - keyboard Done toolbar on every route/token/settings field
   - tap/scroll dismissal where practical
   - fields should not be obscured by the shared dock
6. Web mapping:
   - preserve the web groups from `SystemNavigationModel.ts` conceptually, but do not reproduce browser sidebar chrome on iPhone

# Non-Goals

- No new pairing backend semantics.
- No permission escalation implementation unless already exposed by existing API.
- No removal of diagnostics.

# Acceptance Criteria

1. iPhone System opens to overview/trust status, not raw diagnostics.
2. Pairing is discoverable within one tap from System.
3. Route strings and node IDs are readable, copyable, or intentionally disclosed; no half-cut controls.
4. Revoke/unpair uses confirmation dialog.
5. Keyboard-open route/token field remains visible and dismissible.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Simulator screenshots:
  - System overview
  - Pairing section
  - Routes section
  - keyboard open on a route/token field
- Manual smoke: copy a route/node ID, open pairing, cancel destructive confirmation.
- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`

# Open Questions

- Should developer diagnostics be hidden by a local native toggle, or mirror the web `developer_mode` setting exactly?

# Implementation Notes

## 2026-07-07 compact navigation and unpair confirmation slice

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Replaced the compact iPhone System horizontal section strips with native menu pickers for group and section selection.
- Kept an optional grouped disclosure list for scanning all groups/sections without horizontal scrolling.
- Replaced inline unpair confirmation rows with a native destructive `confirmationDialog`.
- Kept wide/iPad sidebar behavior unchanged.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift clients/apple/Apps/VeliOS/VelApp.swift docs/tickets/apple`

Blocked verification:

- `make apple-build` and generic `xcodebuild` app-target builds fail before Swift compilation because this machine has iOS 26.4 simulator runtimes installed while Xcode reports only the iOS 26.5 SDK/destination requirement.
- Simulator and physical-device screenshots remain required before closeout.
