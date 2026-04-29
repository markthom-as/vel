---
title: iOS Real Device Visual Verification Matrix
status: in_progress
owner: staff-eng
type: verification
priority: medium
created: 2026-04-29
depends_on:
  - 002-ios-now-surface-web-parity-and-scroll-polish.md
  - 003-ios-threads-composer-and-keyboard-ergonomics.md
  - 004-ios-system-pairing-and-settings-information-architecture.md
labels:
  - apple
  - ios
  - visual-regression
  - qa
---

# Context

The iOS pairing work required real-device screenshots because simulator-only proof missed the actual Xcode Devices and phone behavior. UI cleanup should use the same standard: screenshots are part of closeout, not optional decoration.

This ticket creates the final proof matrix for the native Apple surface cleanup pack.

# Ownership

- `docs/tickets/apple/`: owns screenshot evidence notes and closeout checklist.
- `clients/apple/Apps/VeliOS/`: owns any final UI fixes discovered by the matrix.
- Xcode Devices window: preferred physical iPhone screenshot source.

# Required Matrix

Run against a physical iPhone when available. Simulator fallback is acceptable only for secondary Dynamic Type or rotation checks and must be labeled as such.

1. Now
   - default portrait
   - after manual refresh
   - offline/cached state if easy to produce without disrupting pairing
   - increased Dynamic Type
2. Threads
   - conversation list with no keyboard
   - selected conversation with messages
   - composer focused with keyboard open
   - composer after keyboard dismissal
3. System
   - status/trust subsection
   - pairing subsection
   - route/token field with keyboard open
   - diagnostics disclosure collapsed and expanded
4. Navigation
   - tab switching preserves selected state
   - bottom bar does not cover final content
   - pull-to-refresh does not leave duplicated cached/live state
5. iPad or split-view, when available
   - split shell opens
   - Now/Threads/System each fit without overlapping chrome

# Acceptance Criteria

1. Every screenshot shows readable primary actions and no clipped required labels.
2. Keyboard-open screenshots show an obvious dismissal path.
3. Live/cached state is consistent between hero/header and body content.
4. No screen repeats the same status block in multiple stacked sections.
5. Any remaining known limitation is recorded in the relevant implementation ticket before closeout.

# Verification Commands

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination id=<physical-device-id> build`
- `xcrun devicectl device install app --device <physical-device-id> <DerivedData>/Build/Products/Debug-iphoneos/VeliOS.app`
- Xcode Devices `Take Screenshot` button for each physical-device capture.
- `git diff --check -- docs/tickets/apple clients/apple/Apps/VeliOS`

# Closeout Notes

Attach or reference screenshot paths in this ticket during implementation closeout. Use absolute local paths in final agent summaries when showing images back to the operator.

## 2026-04-29 Screenshot Evidence

- Baseline Now default portrait, physical iPhone via Xcode Devices: `/Users/jove/Desktop/Screenshot 2026-04-29 at 1.40.53 AM.png`
- Post-cleanup Now default portrait, physical iPhone via Xcode Devices: `/Users/jove/Desktop/Screenshot 2026-04-29 at 1.59.59 AM.png`

Observed from the post-cleanup Now capture:

- Shared header reports `Live`.
- Active route is rendered as `192.168.1.66:4130`.
- The default Now viewport no longer repeats cached/offline diagnostics.
- Wrapping chips prevent the prior bucket strip clipping.

Remaining matrix gaps:

- Threads closed/open keyboard captures.
- System status/pairing/route field captures.
- Dynamic Type capture.
- Bottom-of-scroll capture for tab bar overlap.

## 2026-04-29 Simulator Iteration Evidence

- Now hierarchy screenshot: `/tmp/vel-ios-now-final-2.png`
- Threads mini-window screenshot: `/tmp/vel-ios-threads-final-2.png`
- System nested settings screenshot: `/tmp/vel-ios-system-final-2.png`

Observed from simulator:

- Now first viewport uses compact status chrome, nudge preview, active task, mini threads, and the docked voice-first composer.
- Threads shows one mini-thread window plus a compact docked composer instead of separate stacked diagnostics cards.
- System uses native grouped list rows and menu pickers instead of horizontal subsection strips.

Remaining matrix gaps after simulator iteration:

- Physical iPhone re-capture for all three surfaces.
- Keyboard-open captures for Now/Threads/System text entry.
- Pairing subsection capture and manual pairing smoke.

## 2026-04-29 Composer Dock Replacement Evidence

Simulator screenshot evidence:

- Now with replacement dock and no native tab bar: `/tmp/vel-ios-dock-now-2.png`
- Threads selected through the dock orb cluster: `/tmp/vel-ios-dock-threads-2.png`
- System selected through the dock orb cluster: `/tmp/vel-ios-dock-system.png`

Observed from simulator:

- The iPhone native tab bar no longer renders under the dock.
- The shared dock keeps plus, text entry, microphone, and surface navigation visible on all three surfaces.
- The right-side orbs expose `Now`, `Threads`, and `System` as accessible buttons, with the active surface marked selected.

Remaining matrix gaps:

- Physical iPhone re-capture after the dock replacement.
- Keyboard-open capture for the shared dock text field.

## 2026-04-29 Top Chrome And Radial Dock Evidence

Simulator screenshot evidence:

- Now with refined top chrome and dock: `/tmp/vel-ios-now-dock-refine-2.png`

Observed from simulator:

- The top capture plus no longer appears on Now; capture is available from the dock.
- The top row reads `Vel` with compact live/cached status.
- The selected Now dock orb uses the Today calendar/checkmark icon.
- The orb order remains fixed as Now, Threads, System while the selected orb changes size and color.

Remaining matrix gaps:

- Physical iPhone re-capture after top chrome refinement.
- Keyboard-open capture for the shared dock text field.

## 2026-04-29 Now Lanes And Nudge Evidence

Simulator screenshot evidence:

- Now with one-line `Vel Now` chrome, real nudge copy, and task lanes: `/tmp/vel-ios-now-lanes-refine-2.png`

Observed from simulator:

- The first Now viewport no longer shows the mini Threads card, inline commitment capture form, or supporting-detail disclosure.
- The top row combines brand, surface, and connected authority state as `Vel`, `Now`, and `Cached · vel-mbp`.
- The Nudge card shows backend nudge title, detail, and actions instead of only a count.
- The Tasks card uses checklist affordances and lane grouping for `Now`, `Today`, and completed counts.

Remaining matrix gaps:

- Physical iPhone re-capture after Now lane refinement.
- Keyboard-open capture for the shared dock text field.
