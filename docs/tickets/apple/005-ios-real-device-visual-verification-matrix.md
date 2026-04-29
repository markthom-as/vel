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
