---
title: Storage Error Boundary Classification
status: baseline shipped
surface: backend, errors
---

# Storage Error Boundary Classification

## Context

`veld` currently maps every `vel_storage::StorageError` to an internal server error by default. Storage already distinguishes validation, not found, invalid timestamp, and data corruption, so callers using `?` can return a generic 500 for errors that should be operator-correctable or classified as bad request/not found/corrupt state.

## Scope

- Centralize `StorageError` to `AppError` classification at the `veld` error boundary.
- Preserve explicit service-specific mappings where they add more context, but remove duplicate mappings when the central boundary is sufficient.
- Add tests for validation, not found, data corruption, and database/internal mapping behavior.
- Keep response envelopes compatible with existing clients.

## Non-Goals

- Redesign the API error envelope.
- Change storage repository error variants beyond what the corruption-surfacing ticket requires.
- Convert every manually mapped storage error in one sweep if it is not needed for the central boundary.

## Verification

- `cargo test -p veld storage_error`
- `cargo fmt --all --check`
