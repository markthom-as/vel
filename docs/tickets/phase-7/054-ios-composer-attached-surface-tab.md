# Ticket 054: iOS Composer Attached Surface Tab

## Owner
- Codex

## Status
- Complete

## Context
The lower surface switcher needs to read as a small attached tab coming out of the composer, not as a full second row inside a large bottom bar. The three controls should feel like a segmented toggle between Now, Threads, and System.

## Goals
- Make the surface switcher look like an attached lower tab.
- Move the switcher visually lower than the input row.
- Keep the input row focused on compose actions only.
- Preserve one-tap switching between all three surfaces.

## Non-goals
- Backend, capture, voice, or route behavior changes.
- Broader Now screen card or header redesign.

## Acceptance Criteria
- The three surface controls render as a compact segmented toggle.
- The toggle is visually attached to and protrudes from the bottom of the input bar.
- `make apple-build` succeeds.
- The app launches on the iPhone 17 Pro Max simulator.
