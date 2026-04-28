# 054: Recall Context Message And Artifact Filter

Status: complete

## Dependencies

- 041-semantic-memory-contract-lock
- 044-semantic-recall-profile-diagnostics
- 048-message-artifact-semantic-source-contract
- 051-semantic-source-kind-diagnostics

## Problem

Ticket 048 added message and artifact records to the local semantic index. The assistant recall context filter still admitted captures and the older Phase 6 entity kinds, which meant indexed message and artifact records could be visible in diagnostics but omitted from normal recall-context queries.

This ticket updates the recall-context source-kind filter so indexed messages and artifacts can participate in local-first recall.

## Non-Goals

- Do not add a storage migration.
- Do not change semantic ranking weights or scoring.
- Do not parse artifact bytes or widen artifact metadata extraction.
- Do not add a new API route or client DTO.

## Ownership

- `crates/veld/src/services/retrieval.rs`: owns recall-context source-kind selection.

## Implementation

1. Add `Artifact` and `Message` to the Phase 6 source-kind filter used by recall-context queries. **Status: complete.**
2. Add a focused test proving the source-kind set includes capture, message, artifact, and the older Phase 6 entity kinds. **Status: complete.**

## Acceptance Criteria

1. Assistant recall-context queries can include message and artifact semantic records once indexed. **Status: complete.**
2. Existing recall pack grouping and scoring behavior remains unchanged. **Status: complete.**
3. No storage, API, or web transport contract changes are introduced. **Status: complete.**

## Verification

- `cargo test -p veld context_source_kinds_include_phase6_message_and_artifact`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/src/services/retrieval.rs docs/tickets/phase-6/054-recall-context-message-artifact-filter.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
