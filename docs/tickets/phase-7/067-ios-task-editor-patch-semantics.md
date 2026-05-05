# 067 - iOS Task Editor Patch Semantics

## Status

Complete

## Problem

The iOS task edit sheet was added as a thin shell over the backend commitment patch API, but two patch semantics need tightening:

- the Now task lane does not expose the existing `commitment_kind`, so the edit sheet must not default edited rows to a synthetic kind
- turning off the due-date toggle should send an explicit JSON `null` for `due_at`, not omit the field

## Scope

- Preserve existing add/edit task UI.
- Do not add client-local task authority or a new task contract.
- Keep text edits disabled until the backend exposes title/text update support.
- Encode due-date clearing correctly for iOS commitment edits.
- Avoid changing commitment kind unless the user explicitly enters one.

## Acceptance Criteria

- Opening the iOS edit sheet does not prefill a synthetic task kind.
- Saving an edit with the due-date toggle off sends `due_at: null`.
- Blank project/kind fields continue to mean no project/kind patch.
- `make check-apple-swift` succeeds.
- `make apple-build` succeeds.

## Verification Results

- `make check-apple-swift`
- `make apple-build`

`make apple-build` succeeded with the existing AppIntents metadata warning: `Metadata extraction skipped. No AppIntents.framework dependency found.`
