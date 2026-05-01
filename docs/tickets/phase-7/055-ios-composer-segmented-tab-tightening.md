# Ticket 055: iOS Composer Segmented Tab Tightening

## Owner
- Codex

## Status
- Complete

## Context
The attached composer surface control should read like a compact segmented control, not a set of loose buttons floating in a large grey bottom cavity. Apple segmented controls are a joined linear set of equal-width segments, and if controls are visually separate they should not pretend to be one joined toggle.

## Goals
- Remove excess open space beneath the input row.
- Make the three surface icons read as one joined segmented control.
- Keep the toggle visually attached below the input capsule.

## Non-goals
- Backend, route, capture, voice, or task list behavior changes.

## Acceptance Criteria
- The surface toggle has a joined control shape with equal-width segments.
- The selected segment is visually distinct without turning each icon into unrelated floating buttons.
- The tab sits close to the input row with no large empty grey area below it.
- `make apple-build` succeeds.
