---
title: Watch Glance Main Surface
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
labels:
  - apple-watch
  - now
  - voice
  - threads
---

# Context

The Apple Watch client should be a reduced edge surface, not a miniature iPhone shell. The main watch screen should foreground the current active task, active nudges, voice input, and a light view into the currently relevant thread. Secondary actions may remain available, but they should not dominate first launch.

# Scope

- Reshape `clients/apple/Apps/VelWatch/ContentView.swift` so the default screen shows only the glance workflow.
- Keep the existing backend-owned `VelWatchStore` action paths and offline queue semantics.
- Add lightweight thread summary state derived from the existing `/v1/now` payload.
- Keep unsupported long-form follow-through handed off to iPhone or Mac.

# Acceptance Criteria

1. Watch first screen prioritizes active task, nudges, voice input, and a light thread view.
2. The thread view is not a full browser or management surface.
3. Existing watch quick actions are not removed, but are visually secondary.
4. Swift package and watch app build checks pass or have recorded blockers.

# Verification

- `swift test --package-path clients/apple/Packages/VelAppleModules` - passed, 7 tests.
- `make apple-build-watch-sim` - passed for the `VelWatch` simulator target. The build still reports the pre-existing watchOS App Store icon asset warning.
