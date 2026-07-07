---
title: iOS Floating Composer Liquid Glass Interaction
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 001-ios-surface-architecture-and-shared-chrome.md
  - 006-ios-feedback-outstanding-web-parity-audit.md
labels:
  - apple
  - ios
  - composer
  - liquid-glass
---

# Context

The native tab bar has been replaced by a shared bottom composer dock, but the current dock is still a first implementation. The target from feedback is a liquid-glass composer bar:

- plus at the left
- text capture/handoff field
- voice as a first-class central input
- fixed-order radial surface orbs on the right
- active orb changes size/color only
- orbs visually merge with the composer bar, approaching a metaball/liquid-glass feel
- dock fits the bottom safe area and keyboard without feeling like a floating tab bar

The web reference is `clients/web/src/core/MessageComposer/MessageComposer.tsx`, adapted to native iOS controls and Liquid Glass APIs.

# Ownership

- `clients/apple/Apps/VeliOS/Views/Shell/`: final home for the dock and surface orb cluster.
- `clients/apple/Apps/VeliOS/Views/Core/`: final home for shared composer controls.
- `clients/apple/Apps/VeliOS/ContentView.swift`: temporary write scope until extraction lands.

# Requirements

1. Composer bar layout:
   - left plus action for capture/options
   - single-line text field with clear placeholder
   - center/primary microphone button
   - radial fixed-order orbs for `Now`, `Threads`, `System`
   - no separate native tab bar
2. Liquid Glass behavior:
   - use `GlassEffectContainer` and `glassEffectID` on iOS 26+
   - provide a material fallback on older OS versions
   - active/inactive orbs should morph/merge visually with the dock during selection or drag
   - inactive orb color should fade rather than reorder or jump
3. Voice state:
   - microphone must remain a first-class visible dock action
   - tap may open the existing Voice sheet or current non-duplex voice flow
   - reserve press-and-hold on the microphone as the future duplex voice gesture
   - the dock should expose pressed/armed visual feedback for hold if it can do so without implementing duplex transport
   - show basic idle/busy/error affordance only if the current model already exposes it without new voice architecture
   - do not implement new duplex voice, live turn-taking, or in-place recording semantics in this ticket
4. Keyboard ergonomics:
   - dock moves or resizes cleanly with the keyboard
   - Done dismisses keyboard
   - field remains visible while typing
   - no content is permanently hidden behind the dock
5. Intent handling:
   - submit text to capture/handoff using existing backend/client routes
   - preserve URL/command intent parsing if already available in native client
   - keep empty submit behavior explicit and non-surprising

# Non-Goals

- No backend command grammar redesign.
- No custom physics engine unless native animation cannot express the required merge.
- No new persistent draft store unless required to avoid data loss.
- No duplex voice implementation; keep that as a later voice-specific ticket.

# Acceptance Criteria

1. Screenshot shows the dock replacing the tab bar and fitting within the bottom safe area.
2. Screenshot with keyboard open shows text field, microphone, and active surface orb still usable.
3. Dragging or tapping surface orbs changes active surface without reordering the orbs.
4. On iOS 26+, the dock uses Liquid Glass APIs; on older OS targets it has a visually compatible material fallback.
5. Tapping the voice action can start the existing voice flow, and press-and-hold is reserved for future duplex voice without requiring duplex transport in this ticket.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Simulator screenshots:
  - dock idle on Now
  - dock with keyboard open
  - dock after switching to Threads and System
- Accessibility tree or UI inspection confirms buttons are labelled and hit targets are reachable.
- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`

# Open Questions

- Should the plus action open a menu, a capture sheet, or immediately create a capture when the text field is empty?

# Decisions

- 2026-04-29: Hold duplex voice transport out of this dock-polish ticket, but reserve the microphone press-and-hold gesture for duplex. Tap should launch or reflect the existing voice path; hold should provide an obvious armed/pressed affordance where practical without implementing live turn-taking yet. Duplex voice should get its own later voice-specific ticket once the dock, routing truth, and Now/Threads/System surfaces are stable.

# Implementation Notes

## 2026-05-04 surface orb rail slice

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Replaced the UIKit segmented surface switcher with fixed-order SwiftUI orbs for `Now`, `Threads`, and `System`.
- Passed the composer glass namespace into the orb rail so iOS 26+ glass IDs live in the same dock interaction group.
- Added tap selection, left/right drag switching, stable active sizing, orange active tint, and material fallback.
- Preserved the existing plus/text/mic/send behavior and left duplex transport out of scope.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`

Blocked verification:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build` and `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build` both stalled after build description/package setup and were interrupted before compile output.

## 2026-07-07 mic hold affordance slice

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Replaced the composer mic double-tap duplex shortcut with a touch-and-hold path that opens the existing voice sheet.
- Kept single tap mapped to the current inline push-to-talk capture behavior.
- Added a pressed/armed ring state while the long press is recognized, without adding new duplex transport.
- Updated the accessibility hint from double-tap to touch-and-hold.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift clients/apple/Apps/VeliOS/VelApp.swift docs/tickets/apple`

Blocked verification:

- `make apple-build` and generic `xcodebuild` app-target builds fail before Swift compilation because this machine has iOS 26.4 simulator runtimes installed while Xcode reports only the iOS 26.5 SDK/destination requirement.
