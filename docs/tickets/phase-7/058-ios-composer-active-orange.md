# Ticket 058: iOS Composer Active Orange Cleanup

## Owner
- Codex

## Status
- Complete

## Context
The bottom composer should reserve Vel orange for active states. Idle buttons, attachment choices, and inactive voice status should use system secondary styling so orange clearly means selected, recording, or submit-ready.

## Goals
- Keep orange for the selected surface segment.
- Keep orange for active voice recording and submit-ready send affordance.
- Remove orange from idle attachment/menu affordances and inactive status chrome.

## Non-goals
- Changing composer behavior, routing, capture, or voice logic.
- Changing non-composer Vel brand usage elsewhere in the app.

## Acceptance Criteria
- Idle composer controls use system secondary/neutral styling.
- Orange remains visible for selected/active composer states only.
- `make apple-build` succeeds.
