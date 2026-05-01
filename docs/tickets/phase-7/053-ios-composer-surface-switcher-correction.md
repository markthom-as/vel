# Ticket 053: iOS Composer Surface Switcher Correction

## Owner
- Codex

## Status
- Complete

## Context
Ticket 052 compacted surface switching into a trailing menu button in the composer. That interaction hides primary navigation behind an ambiguous compose-adjacent control and does not match the intended UX.

## Goals
- Remove the ambiguous trailing surface menu from the text composer row.
- Keep Now, Threads, and System switching explicit and one-tap.
- Preserve the cleaner input hierarchy from the prior polish pass.

## Non-goals
- Backend, route, voice, capture, or task-lane behavior changes.
- Broader header or task-card redesign.

## Acceptance Criteria
- Surface switching is visible as explicit segmented controls, not a hidden menu.
- The text field row contains compose actions only: attachment, text input, and voice/send behavior.
- `make apple-build` succeeds.
- The app launches on the iPhone 17 Pro Max simulator.
