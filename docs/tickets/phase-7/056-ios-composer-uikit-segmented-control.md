# Ticket 056: iOS Composer UIKit Segmented Control

## Owner
- Codex

## Status
- Complete

## Context
The composer surface switcher should use default UIKit segmented-control behavior instead of custom SwiftUI capsule drawing. The current handmade selected fill can ignore divider boundaries and makes the lower composer chrome feel less native.

## Goals
- Replace the custom surface toggle drawing with a UIKit-backed segmented control.
- Move the composer chrome lower in the bottom safe-area region.
- Increase the surface toggle target size while keeping the composer dense.
- Preserve Vel's dark/orange accent without overriding UIKit's core segmented-control behavior.

## Non-goals
- Backend, capture, voice, task list, or navigation behavior changes.

## Acceptance Criteria
- The surface switcher is backed by `UISegmentedControl`.
- The selected fill respects default segment boundaries and dividers.
- The bottom composer sits lower and the toggle is larger than the previous custom capsule.
- `make apple-build` succeeds.
