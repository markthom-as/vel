---
title: iOS Surface Architecture And Shared Chrome
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on: []
labels:
  - apple
  - ios
  - swiftui
  - ui-architecture
---

# Context

`clients/apple/Apps/VeliOS/ContentView.swift` currently owns the entire native app shell and every major surface. That makes duplication easy to reintroduce and makes visual cleanup risky because Now, Threads, System, capture, voice, pairing, and rendering helpers are tightly coupled.

The web client has the desired structural precedent:

- `clients/web/src/core/` for reusable components
- `clients/web/src/shell/` for application chrome
- `clients/web/src/views/now/`, `views/threads/`, and `views/system/` for surface-specific behavior

The Apple client should mirror that separation in SwiftUI while staying native.

# Ownership

- `clients/apple/Apps/VeliOS/ContentView.swift`: shrink to app shell wiring and route composition.
- `clients/apple/Apps/VeliOS/Views/Shell/`: new home for `SurfaceNavigationScaffold`, hero/header, bottom/split navigation helpers, and quick-entry sheet wiring.
- `clients/apple/Apps/VeliOS/Views/Core/`: new home for shared section cards, status rows, metric chips, route summaries, empty/error/loading states, and button styling helpers.
- `clients/apple/Apps/VeliOS/Views/Now/`, `Views/Threads/`, `Views/System/`: new homes for existing major surface views after extraction.

# Requirements

1. Split `ContentView.swift` into focused files without changing behavior.
2. Introduce one shared Apple surface chrome model for:
   - title and subtitle
   - live/cached badge
   - authority label
   - active/configured/trusted route summary
   - primary quick actions
   - iPhone bottom composer/navigation dock
3. Remove duplicate `ConnectionSummaryRow` usage from surface bodies when the same state is already visible in shared chrome or the System status subsection.
4. Replace ad hoc status text blocks with one shared native `SurfaceState` equivalent inspired by `clients/web/src/core/SurfaceState`.
5. Replace repeated section/card modifiers with shared components that enforce consistent padding, corner radius, text wrapping, and Dynamic Type behavior.
6. Keep route handlers and backend DTOs untouched.

# Non-Goals

- No visual redesign beyond structure, deduplication, and shared chrome.
- No backend route changes.
- No new feature behavior.
- No removal of existing user-facing functionality; move or collapse it instead.

# Acceptance Criteria

1. `ContentView.swift` no longer contains Now, Threads, System, capture, voice, pairing, and helper implementations in one file.
2. Connection state appears once per screen unless a System diagnostic subsection explicitly expands it.
3. Now, Threads, and System use the same surface header/chrome component.
4. Shared card/chip/row components have stable dimensions and wrap long text instead of forcing horizontal overflow by default.
5. The native shell still supports iPhone surface switching through the custom composer/navigation dock and iPad `NavigationSplitView`.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build`
- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS`
- Manual smoke on iPhone or simulator: launch, switch `Now`/`Threads`/`System`, open capture and voice sheets, confirm no missing surface.

# Implementation Notes

## 2026-04-29 first cleanup slice

- Compacted `SurfaceHeroHeader` into a shared live/cached badge plus wrapping role/authority/route chips.
- Added a shared keyboard `Done` toolbar path through `SurfaceNavigationScaffold`.
- Removed repeated runtime/status chrome from the default Now and Threads bodies where the shared header already carries the live route state.
- File extraction into `Views/Shell`, `Views/Core`, and surface-specific folders remains outstanding, so this ticket stays `in_progress`.

## 2026-04-29 composer dock replacement slice

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Replaced the iPhone `TabView` shell with a single `NavigationStack` plus `FloatingComposerDock`, removing the native tab bar entirely.
- Moved capture, text entry, first-class voice input, and surface switching into one shared bottom dock.
- Added the right-side surface orb cluster with tap and horizontal drag navigation; on iOS 26+ the cluster uses `GlassEffectContainer`, per-orb `glassEffectID`, and interactive Liquid Glass effects so the active/inactive orbs morph together.
- Left the iPad split-view shell unchanged.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Simulator screenshots show the native tab bar is gone on Now, Threads, and System.

## 2026-04-29 top chrome and radial dock refinement

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Removed the iPhone top-right capture menu so capture now lives in the shared composer dock.
- Replaced the navigation title area with app-owned top chrome: `Vel` on the left with live/cached status at the top of the surface.
- Changed the Now surface icon to a calendar/checkmark-style Today symbol.
- Changed the surface orb cluster to keep fixed Now/Threads/System ordering; selection now changes size and color only.
- Tightened the dock height and padding so it sits closer to the bottom safe area.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Simulator accessibility tree shows only the dock capture button and selected Now as `calendar.badge.checkmark`.
