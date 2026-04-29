---
title: iOS Now Surface Web Parity And Scroll Polish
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
  - now
  - ui
---

# Context

The native Now screen is now receiving live data, but the presentation still feels like debug cards stacked in a scroll view. Recent screenshots showed:

- duplicate Now identity in the hero and the Now content card
- horizontal chip strips where text and controls can be clipped
- large runtime/status cards consuming prime space
- bottom tab bar overlap risk handled by per-screen padding
- too much supporting detail visible before the active task flow is resolved

The web Now surface provides the parity target: current state, metric strip, task lane, nudges, schedule, and compact supporting detail should be separate, scannable regions with clear hierarchy.

# Ownership

- `clients/apple/Apps/VeliOS/Views/Now/`: owns the native Now screen and view-specific model helpers.
- `clients/apple/Apps/VeliOS/Views/Core/`: owns reusable metric chip, section card, object row, and status state components introduced by ticket `001`.
- `clients/apple/Apps/VeliOS/ContentView.swift`: route only, after ticket `001`.

# Requirements

1. Make the first viewport match the product priority:
   - live/cached and route state in shared chrome only
   - compact date/context line
   - current state metric strip
   - task lane next action
   - nudge/thread counts as compact controls
2. Remove duplicate `Now` section heading when the screen navigation title and surface chrome already identify the surface.
3. Replace horizontal chip strips with one of:
   - wrapping `LazyVGrid` chips
   - segmented controls for mutually exclusive filters
   - disclosure rows for lower-priority buckets
4. Ensure long backend text wraps cleanly in cards and never hides actions.
5. Keep runtime diagnostics out of the main Now body except for a compact offline state; detailed route failures belong in System.
6. Preserve direct actions:
   - refresh
   - quick capture
   - open threads
   - act on current/next task where the backend route already exists
7. Keep the data source as `store.now`, `store.nudges`, `store.commitments`, `store.actionItems`, and `store.projects`; do not reintroduce direct offline-cache reads in the view.

# Non-Goals

- No new backend Now contract.
- No new task-lane mutation semantics beyond existing actions.
- No major visual theme change unrelated to hierarchy and clipping.

# Acceptance Criteria

1. The iPhone first viewport no longer shows duplicate Now headers or a full runtime diagnostic card when live.
2. No chip/control in Now is partially cut off on iPhone portrait at default Dynamic Type.
3. The replacement composer/navigation dock does not cover the final visible Now content.
4. Pull-to-refresh and the explicit refresh button both repaint the visible Now state.
5. The screen remains useful when offline: compact cached state appears, but detailed route failure logs are not repeated across cards.

# Verification

- Physical iPhone screenshot from Xcode Devices for default portrait.
- iPhone screenshot after increasing Dynamic Type at least one step, or simulator equivalent if physical setting change is impractical.
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build`
- If touched helpers have pure formatting logic, add focused Swift tests or previews where practical.

# Implementation Notes

## 2026-04-29 live first-viewport cleanup

Physical screenshot evidence:

- Baseline before cleanup: `/Users/jove/Desktop/Screenshot 2026-04-29 at 1.40.53 AM.png`
- Post-cleanup physical iPhone screenshot from Xcode Devices: `/Users/jove/Desktop/Screenshot 2026-04-29 at 1.59.59 AM.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Hides the full runtime diagnostics card while `veld` is reachable and there are no route failures.
- Replaces the duplicated `Vel Now` body header with a compact date/context card below the navigation title.
- Converts header buckets and current-state counters from horizontal strips to adaptive wrapping grids.
- Removes the duplicated active-lane action block from `Current state`; next work remains visible in the compact current-state content and the dedicated task lane remains the owner for task actions.
- Adds interactive keyboard dismissal to the Now scroll view.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build`
- Physical screenshot shows live state over `192.168.1.66:4130` with no cached/unavailable copy in the first viewport.

Still outstanding for ticket closeout:

- Dynamic Type screenshot.
- Manual pull-to-refresh screenshot.
- Final bottom-tab overlap check at the end of the full Now scroll, not only the first viewport.

## 2026-04-29 simulator hierarchy iteration

Simulator screenshot evidence:

- Baseline simulator screenshot before this hierarchy pass: `/tmp/vel-ios-before.png`
- Post-iteration Now simulator screenshot: `/tmp/vel-ios-now-final-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Changed the iPhone surface navigation title mode to inline so the shared status bar owns the first screen position.
- Reordered Now to match the mobile web hierarchy: compact status chrome, `Nudges`, `Active task`, mini `Threads`, then schedule and supporting detail.
- Removed offline/runtime diagnostics from the primary Now stack; route detail remains a System concern.
- Reduced the default nudge preview to the top actionable backend nudge with a count of hidden nudges.
- Added a docked Now composer with a first-class microphone action, text entry, and capture/send affordance.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`

## 2026-04-29 Now top chrome and dock fit refinement

Simulator screenshot evidence:

- Now with top `Vel` status chrome, dock-only plus, and radial Today orb: `/tmp/vel-ios-now-dock-refine-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Moved the Now top capture plus into the shared composer dock by removing iPhone toolbar quick actions.
- Replaced the centered navigation title with a top-left `Vel` label and compact live/cached status.
- Kept the Now section title inside the surface status card instead of duplicating it in the navigation bar.
- Changed the Now orb icon from a sun to `calendar.badge.checkmark`.
- Reduced composer dock padding and control sizes so the dock fits the bottom viewport better.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift`

## 2026-04-29 Now lanes and real nudges refinement

Simulator screenshot evidence:

- Now with one-line top chrome, real nudge content, and web-like task lanes: `/tmp/vel-ios-now-lanes-refine-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Collapsed the shared iPhone surface header to one line: brand-orange `Vel`, active surface title, and combined live/cached plus connected authority label.
- Removed the Now-page mini Threads card, inline commitment capture form, and supporting-detail disclosure from the primary Now stack.
- Changed `Nudges` to render up to three real backend or local nudges before summarizing overflow.
- Replaced the separate active-task and task-lane cards with a single `Tasks` card using checkbox/checklist affordances, metric chips, and `Now`, `Today`, `At risk`, and `Completed` lane groups.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/002-ios-now-surface-web-parity-and-scroll-polish.md docs/tickets/apple/005-ios-real-device-visual-verification-matrix.md`

## 2026-04-29 shared composer dock replacement

Simulator screenshot evidence:

- Now with replacement dock and no native tab bar: `/tmp/vel-ios-dock-now-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Removed the Now-only bottom composer safe-area inset.
- Uses the shared `FloatingComposerDock` for capture, text entry, first-class voice input, and surface switching.
- Keeps the web-like Now hierarchy intact while replacing the native tab bar with the custom Liquid Glass dock.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
