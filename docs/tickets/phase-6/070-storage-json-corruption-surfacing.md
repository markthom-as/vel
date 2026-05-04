---
title: Storage JSON Corruption Surfacing
status: baseline shipped
surface: storage, backend
---

# Storage JSON Corruption Surfacing

## Context

Several repositories parse persisted JSON with `unwrap_or_else` fallbacks to `{}` or `Null`. For Vel's local-first memory and provenance model, silently replacing corrupt data hides the corruption and can erase operator-relevant evidence.

## Scope

- Replace silent JSON parse fallbacks in high-value storage repositories with `StorageError::DataCorrupted`.
- Cover commitment metadata, signals, nudges, assistant transcripts, and settings reads.
- Keep serialization failures mapped to validation or data-corruption errors rather than silently writing `{}`.
- Add focused repository tests that insert invalid JSON and assert a corruption error.

## Non-Goals

- Build a repair UI.
- Migrate or rewrite existing user data.
- Make low-value optional provider payload parsing fail global flows unless it is durable Vel state.

## Verification

- `cargo test -p vel-storage invalid_commitment_metadata_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_signal_payload_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_nudge_metadata_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_nudge_event_payload_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_assistant_transcript_metadata_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_setting_json_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_artifact_metadata_surfaces_data_corruption`
- `cargo test -p vel-storage invalid_inferred_state_context_surfaces_data_corruption`
- `cargo fmt --all --check`
