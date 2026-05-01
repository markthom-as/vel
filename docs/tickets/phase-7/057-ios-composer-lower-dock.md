# Ticket 057: iOS Composer Lower Dock

## Owner
- Codex

## Status
- Complete

## Context
The UIKit-backed composer surface control now has the right control model, but the whole composer group still sits too high above the bottom edge. The input bar and segmented toggle should move down together while preserving their internal spacing.

## Goals
- Move the entire bottom composer group lower.
- Keep the input bar and segmented toggle aligned as one dock.
- Avoid adding extra grey/open space below the toggle.

## Non-goals
- Changing composer actions, capture behavior, voice behavior, or task-list layout.

## Acceptance Criteria
- The input bar and toggle both sit visibly lower on iPhone Pro Max.
- The segmented control remains UIKit-backed.
- `make apple-build` succeeds.
