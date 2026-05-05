# 070 - Provider-Neutral Now Refresh And Task Docs

## Status

Complete

## Problem

Vel can now project and run local tasks without Todoist, but the iOS Now refresh fallback still assumed Todoist when integration posture had not loaded. User docs also described the Now task lane as Todoist-backed, which makes local task operation look secondary or unsupported.

## Scope

- Keep iOS Now refresh thin over backend-owned integration state.
- Do not assume optional providers when integration posture is unavailable.
- Update user-facing task wording so local commitments are the task substrate and Todoist is optional sync/writeback.

## Acceptance Criteria

- iOS Now refresh does not default to Todoist sync when integration state is unavailable.
- User docs describe Now tasks as local commitments, with Todoist as optional integration.
- Apple Swift/package checks pass.

## Verification Results

- `make check-apple-swift`
- `make apple-build`

`make apple-build` succeeded with the existing AppIntents metadata warning: `Metadata extraction skipped. No AppIntents.framework dependency found.`
