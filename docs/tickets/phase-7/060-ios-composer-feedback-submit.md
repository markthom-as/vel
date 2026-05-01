# Ticket 060: iOS Composer Feedback and Submit

## Owner
- Codex

## Status
- Complete

## Context
The iOS bottom composer can show error/status text indefinitely because it reads directly from long-lived model state. Submitting text also feels inert: the composer waits for the async store action before clearing or showing any feedback.

## Goals
- Make composer toast/status messages fade out automatically after a short delay.
- Give text submission immediate visible feedback.
- Show a real right-side send control when composer text is present.
- Clear the composer optimistically after a valid submit.
- Preserve the existing local-first store/offline queue behavior.

## Non-goals
- Changing backend capture semantics.
- Redesigning the composer chrome.
- Changing the broader voice/capture screens.

## Acceptance Criteria
- Composer error/status text disappears automatically.
- Typing text reveals a tappable send button in the composer accessory slot.
- Sending typed composer text clears the input promptly and shows a short submitted/queued status.
- Empty submit still opens the capture sheet.
- `make apple-build` succeeds.
