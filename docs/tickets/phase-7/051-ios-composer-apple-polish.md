# Ticket 051: iOS Composer Apple Polish

## Owner
- Codex

## Status
- Complete

## Context
The iPhone Now surface already ships a dense bottom composer with attachment, text, voice, and surface-switching controls. The current visual treatment uses strong floating chrome and saturated orange controls, which preserves Vel identity but reads less native on iOS.

This ticket tightens the composer into a more Apple-native bottom control without changing backend contracts, capture semantics, voice semantics, or surface ownership.

## Goals
- Make the iOS bottom composer feel closer to system controls while retaining the dark Vel look and orange primary accents.
- Preserve high information density and one-tap access to core surfaces.
- Keep the Apple client as a thin SwiftUI shell over daemon-owned behavior.

## Non-goals
- New capture, voice, routing, or backend behavior.
- Reworking task lane styling or Now contract data.
- Changing iPad, watchOS, macOS, or web surfaces.

## Implementation Notes
- Scope edits to `clients/apple/Apps/VeliOS/ContentView.swift`.
- Prefer system material, fill, and foreground styles over hard-coded black/orange surfaces where possible.
- Keep orange for primary or active states: send-ready, active route, and recording.
- Keep the composer compact enough for the visible task list to remain dense.

## Acceptance Criteria
- The plus, text input, surface switcher, and mic/send affordances sit in one coherent bottom composer row.
- Secondary controls are visually quieter than active/primary controls.
- The route switcher no longer floats over task content as a separate vertical stack.
- Existing attachment, text submit, route switch, inline voice, and duplex voice entry behavior remains wired.
- `make apple-build` succeeds.
