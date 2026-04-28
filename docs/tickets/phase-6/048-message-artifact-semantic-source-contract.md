# 048: Message And Artifact Semantic Source Contract

Status: complete

## Dependencies

- 041-semantic-memory-contract-lock
- 044-semantic-recall-profile-diagnostics
- 047-semantic-processing-job-health

## Problem

`SemanticSourceKind::Message` and `SemanticSourceKind::Artifact` are already domain variants, but ticket 041 intentionally kept them out of the first Phase 6 indexing set until a follow-on ticket named exact storage ownership and provenance fields.

This ticket is that follow-on contract. Message indexing and artifact metadata indexing are implemented for storage rebuilds.

## Non-Goals

- Do not index arbitrary artifact bytes.
- Do not introduce a hosted embedding service or cloud extraction dependency.
- Do not parse UI/client-only message state as semantic truth.
- Do not change assistant transcript indexing; transcript notes remain `TranscriptNote`.
- Do not convert processing jobs into a full background rebuild worker in this slice.

## Ownership

- `vel-core`: already owns `SemanticSourceKind::Message`, `SemanticSourceKind::Artifact`, and `SemanticProvenance` fields.
- `vel-storage`: owns persistence, rebuild indexing, and any local text extraction used for these source kinds.
- `veld`: may call storage APIs but must not own semantic source semantics.
- API DTOs and clients: unchanged unless a later diagnostics or recall display ticket explicitly needs new fields.

## Message Contract

Index messages from the `messages` table only when storage can derive stable user-visible text from `content_json`.

Initial message indexing rules:

1. Source kind: `Message`.
2. Record ID: stable prefix `msg` plus message ID.
3. Source ID and chunk ID: message ID.
4. Content text: locally extracted plain text from supported message content shapes.
5. Metadata: conversation ID, role, kind, status, and importance when present.
6. Provenance: `message_id`; no transcript ID unless the source row is an assistant transcript.
7. Occurred time: message `updated_at` when present, otherwise `created_at`.

Unsupported or non-text content shapes must be skipped rather than indexed as JSON syntax. The extraction helper should be small, deterministic, and covered by tests with representative current `content_json` shapes.

## Artifact Contract

Index artifacts only when the artifact row itself contains enough local, non-secret text metadata to produce a useful record. This ticket does not authorize reading arbitrary artifact storage URIs.

Initial artifact indexing rules:

1. Source kind: `Artifact`.
2. Record ID: stable prefix `artifact` plus artifact ID.
3. Source ID and chunk ID: artifact ID.
4. Content text: title, artifact type, MIME type, storage kind, and selected text metadata fields.
5. Metadata: artifact type, MIME type, storage kind, privacy class, sync class, content hash presence, and size bytes when present.
6. Provenance: `artifact_id`; `run_id` only when indexing is driven by an explicit run-artifact relation in a later slice.
7. Occurred time: artifact `updated_at`.

Metadata text extraction must use an allowlist. It must not index secrets, full file paths as semantic content, opaque JSON blobs, or large nested values.

## Implementation Steps

1. Add storage-only helper tests for message content extraction from supported `content_json` shapes. **Status: complete.**
2. Add `upsert_message_record_in_tx` and include messages in `rebuild_semantic_memory_index`. **Status: complete.**
3. Add storage-only helper tests for artifact metadata text allowlisting. **Status: complete.**
4. Add `upsert_artifact_record_in_tx` and include artifacts in `rebuild_semantic_memory_index`. **Status: complete.**
5. Extend the Phase 6 semantic repository coverage test so recall can retrieve one `Message` hit and one `Artifact` hit with provenance. **Status: complete.**

## Acceptance Criteria

1. Message indexing skips unsupported content shapes without failing rebuilds. **Status: complete.**
2. Artifact indexing never reads artifact bytes or follows storage URIs. **Status: complete.**
3. Message and artifact hits include persisted embedding profile fields through the existing recall diagnostics path. **Status: complete.**
4. Rebuild remains idempotent by source object and embedding revision. **Status: complete.**
5. Tests prove both source kinds can be queried by semantic and lexical terms. **Status: complete.**

## Verification

- `cargo test -p vel-storage semantic_message_content_text`
- `cargo test -p vel-storage semantic_artifact_metadata_text`
- `cargo test -p vel-storage semantic_memory_repo_indexes_phase6_message_source`
- `cargo test -p vel-storage semantic_memory_repo_indexes_phase6_artifact_source`
- `cargo test -p veld semantic`
- `cargo fmt --all --check`
- `git diff --check -- crates/vel-storage/src/repositories/semantic_memory_repo.rs docs/tickets/phase-6/048-message-artifact-semantic-source-contract.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
