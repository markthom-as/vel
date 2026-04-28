---
title: Semantic Recall Profile Diagnostics
status: complete
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-28
depends_on:
  - 041-semantic-memory-contract-lock
labels:
  - vel-core
  - vel-storage
  - veld
  - memory
  - retrieval
  - phase-6
---

# Context & Objectives

Ticket `041` locked the local sparse semantic-memory profile and required retrieval hits to remain explainable from persisted embedding profile data. The storage layer already persisted `embedding_model` and `embedding_revision`, but `SemanticHit` and recall-context output dropped those fields.

This ticket closes that diagnostics gap without adding a new backend, migration, route, or hosted dependency.

# Ownership

- `crates/vel-core/src/semantic.rs`: owns `SemanticHit` and `RecallContextHit` transport-neutral fields.
- `crates/vel-api-types/src/assistant_entry.rs`: maps recall-context profile fields into API/chat DTOs.
- `crates/vel-storage/src/repositories/semantic_memory_repo.rs`: maps persisted profile fields into hit records.
- `crates/veld/src/services/retrieval.rs` and chat-tool tests: prove recall packs preserve the fields.

# Technical Requirements

- Include `embedding_model` and `embedding_revision` on `SemanticHit`.
- Preserve those fields when converting `SemanticHit` into `RecallContextHit`.
- Read the fields from `semantic_memory_records`; do not infer them from current backend constants at query time.
- Keep this local-first and schema-free because the fields already exist in storage.

# Acceptance Criteria

1. Semantic search hits include persisted embedding model and revision. **Status: complete.**
2. Recall-context packs include the same model and revision per hit. **Status: complete.**
3. Existing semantic fixtures and query behavior remain compatible. **Status: complete.**

# Verification

- `cargo test -p vel-core semantic`
- `cargo test -p vel-api-types recall_context`
- `cargo test -p vel-storage semantic`
- `cargo test -p veld recall_context_tool_returns_typed_pack`
- `cargo test -p veld recall_context_pack_groups_hits_by_source_kind`
- `git diff --check -- crates/vel-core/src/semantic.rs crates/vel-api-types/src/assistant_entry.rs crates/vel-api-types/src/lib.rs crates/vel-storage/src/repositories/semantic_memory_repo.rs crates/veld/src/services/retrieval.rs crates/veld/src/services/chat/tools.rs docs/tickets/phase-6/044-semantic-recall-profile-diagnostics.md`
