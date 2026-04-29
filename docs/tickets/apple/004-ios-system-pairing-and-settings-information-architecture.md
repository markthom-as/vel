---
title: iOS System Pairing And Settings Information Architecture
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 001-ios-surface-architecture-and-shared-chrome.md
labels:
  - apple
  - ios
  - system
  - pairing
  - settings
---

# Context

The native System surface has started to mirror the web System surface, but it still exposes too much low-level detail in compact iPhone layouts. Pairing, route status, operator token, integrations, embedded bridge diagnostics, connect runtime controls, projects, capabilities, appearance, accessibility, and docs all live in one large `SettingsTab`.

The web target is:

- `clients/web/src/views/system/SystemView.tsx`
- `SystemSurfaceLayout.tsx`
- `SystemSidebarNav.tsx`
- `SystemSectionContent.tsx`
- `SystemNodePairingSection.tsx`

Native iOS should preserve Apple conventions: grouped settings, forms for inputs, confirmation dialogs for destructive actions, disclosure for advanced diagnostics, and clear separation between paired/trusted/reachable/synced state.

# Ownership

- `clients/apple/Apps/VeliOS/Views/System/`: owns System surface, subsection navigation, pairing, trust/status, diagnostics, integrations, and preferences.
- `clients/apple/Apps/VeliOS/Views/Core/`: owns shared status rows, route summary rows, forms, and destructive confirmation helpers.
- `clients/apple/VelAPI/Sources/VelAPI`: only if existing pairing DTO helpers need naming cleanup for UI clarity.

# Requirements

1. Split System into clear native subsections:
   - Status
   - Pairing
   - Routes
   - Integrations
   - Runtime diagnostics
   - Preferences
2. Make iPhone compact navigation vertical or list-based by default; avoid multiple horizontal subsection strips.
3. Keep pairing as a task-focused flow:
   - this phone identity
   - trusted desktop authority
   - granted scopes
   - live/reachable/synced state
   - QR/manual key entry
   - linked devices
4. Distinguish these states everywhere:
   - paired/trusted
   - currently reachable
   - last successful sync
   - route candidates
   - granted permissions
5. Move deep debug content behind disclosures:
   - embedded bridge symbols
   - connect runtime streams
   - raw route attempts
   - raw IDs unless needed for copy/debug
6. Add consistent keyboard dismissal to route/token/operator-token fields.
7. Use confirmation dialogs for unpair/revoke/destructive actions.

# Non-Goals

- No permission escalation flow implementation unless already available.
- No new pairing backend semantics.
- No removal of diagnostics; hide them behind intentional navigation.
- No storing or logging operator tokens in new places.

# Acceptance Criteria

1. On iPhone, System opens to concise status/trust information, not raw diagnostics.
2. Pairing can be found without scrolling through runtime debugging controls.
3. Route strings and node IDs wrap, truncate with copy affordances, or disclose intentionally; they are not half-cut controls.
4. Keyboard can be dismissed from every System text entry field.
5. Unpair/revoke actions require explicit confirmation.
6. The visible information architecture maps cleanly to the web System groups while using native grouped settings/forms.

# Verification

- Physical iPhone screenshots from Xcode Devices:
  - System status
  - Pairing subsection
  - route/token field with keyboard open
- Manual check of QR/manual pairing entry still works or remains explicitly unchanged.
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build`
- `git diff --check -- clients/apple/Apps/VeliOS`

# Implementation Notes

## 2026-04-29 simulator settings-navigation iteration

Simulator screenshot evidence:

- Post-iteration System simulator screenshot: `/tmp/vel-ios-system-final-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Replaced compact iPhone horizontal System navigation strips with native menu pickers for group and page.
- Compacted the System header into an Apple-style grouped status summary.
- Moved embedded bridge details behind a `DisclosureGroup` so runtime debug detail is no longer expanded by default.
- Removed explanatory copy from the default status card so the first System viewport is status and navigation, not documentation.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift`

Still outstanding for ticket closeout:

- Physical iPhone System status and pairing screenshots.
- Keyboard-open route/token field screenshot.
- Manual QR/manual pairing smoke after this UI-only pass.
