# 055: Recall Focus Message And Artifact Provenance

Status: complete

## Dependencies

- 044-semantic-recall-profile-diagnostics
- 048-message-artifact-semantic-source-contract
- 054-recall-context-message-artifact-filter

## Problem

Assistant recall-context hits already carry typed provenance, including `message_id` and `artifact_id`. After ticket 054, message and artifact hits can enter recall-context queries, but assistant focus-line formatting still preferred note, project, person, thread, and capture IDs before falling back to `source_id`.

This made message and artifact focus lines less reviewable than the underlying recall payload.

## Non-Goals

- Do not change ranking or retrieval filters.
- Do not change the recall DTO shape.
- Do not expose artifact bytes or message content beyond the existing snippet.
- Do not add a new chat tool.

## Ownership

- `crates/veld/src/services/chat/tools.rs`: owns assistant-context focus-line formatting.

## Implementation

1. Prefer `message_id` and `artifact_id` provenance before falling back to `source_id`. **Status: complete.**
2. Add focused coverage proving message and artifact focus lines retain their durable provenance IDs. **Status: complete.**

## Acceptance Criteria

1. Message recall focus lines identify the durable `message_id` when present. **Status: complete.**
2. Artifact recall focus lines identify the durable `artifact_id` when present. **Status: complete.**
3. Existing recall hit scores, snippets, and DTO fields are unchanged. **Status: complete.**

## Verification

- `cargo test -p veld assistant_focus_lines_preserve_message_and_artifact_refs`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/src/services/chat/tools.rs docs/tickets/phase-6/055-recall-focus-message-artifact-provenance.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
