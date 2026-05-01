# Ticket 059: iOS Composer Input Stability

## Owner
- Codex

## Status
- Complete

## Context
After lowering the iOS composer dock, scrolling near the bottom of the simulator appeared to freeze or terminate the visible app session. Reproduction narrowed the trigger to pressing the inline mic button: the iOS simulator's local speech recognition service tries to load a Siri understanding asset with a missing `mini.json`, reports "Failed to initialize recognizer", and can leave the composer feeling stuck.

The dock also used a visual offset inside the bottom `safeAreaInset`, which could separate drawn chrome from its layout and hit-test region during bottom gestures.

## Goals
- Keep the composer visually low without using a post-layout vertical offset.
- Preserve the UIKit-backed segmented control.
- Keep bottom composer hit testing stable.
- Keep simulator inline voice capture out of the custom tap and audio startup paths.

## Non-goals
- Changing capture, task list, or backend behavior.
- Removing device voice capture.

## Acceptance Criteria
- The composer dock no longer uses a vertical visual offset for placement.
- The dock remains low through layout padding.
- Repeated scroll gestures on the iPhone Pro Max simulator do not freeze or terminate the app.
- The inline mic is non-launching on simulator instead of entering the broken local recognizer path.
- `make apple-build` succeeds.
