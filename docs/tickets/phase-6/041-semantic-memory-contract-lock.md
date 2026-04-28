---
title: Semantic Memory Contract Lock
status: planned
owner: staff-eng
type: architecture
priority: high
created: 2026-04-28
depends_on:
  - 009-semantic-memory-rag
  - 017-execution-tracing-reviewability
labels:
  - vel-core
  - vel-storage
  - veld
  - memory
  - retrieval
  - phase-6
---

# Context & Objectives

Historical ticket `009-semantic-memory-rag.md` now contains useful contract decisions, but it still describes a broad semantic-memory implementation. This ticket extracts the next safe Phase 6 slice: lock the contract before storage migrations, embedding jobs, or retrieval services widen.

# Ownership

- `vel-core`: owns semantic-memory domain contracts and source-object identifiers.
- `vel-storage`: owns index metadata, migrations, and repository seams after contracts are locked.
- `veld`: owns embedding/rebuild orchestration, retrieval blending, and diagnostics.
- Docs/config schemas: own operator-visible profile and backend contract examples when the boundary stabilizes.

# Technical Requirements

- Define the semantic source-object set for the first implementation pass: captures, artifacts, threads, or a narrower subset.
- Define embedding profile fields: model identifier, embedding revision, vector dimension, backend family, and local-first fallback behavior.
- Define rebuild triggers through the existing job/reprocessing boundary rather than blocking capture/write paths.
- Define hybrid ranking diagnostics: lexical score, semantic score, embedding revision, final score, and durable provenance links.
- Define stale/mixed-index behavior when embedding revisions change.

# Non-Goals

- No mandatory hosted embedding service.
- No graph expansion beyond the first named source-object set.
- No storage migration until contracts and fixtures are accepted.
- No opaque ranking output without durable source provenance.

# Implementation Steps

1. Audit existing search, artifact, capture, and thread identifiers and choose the first source-object set.
2. Draft or update contract docs for semantic records, embedding profiles, rebuild jobs, and retrieval diagnostics.
3. Add fixture examples for one indexable object and one hybrid retrieval result.
4. Identify the first storage migration and service entrypoint that a follow-on implementation ticket would own.
5. Update historical ticket `009` only if needed to point to this Phase 6 contract lock as the active prerequisite.

# Acceptance Criteria

1. Future implementation agents do not need to choose source-object semantics, embedding profile fields, rebuild behavior, or ranking diagnostic shape.
2. The contract preserves local-first operation and can run without mandatory cloud dependencies.
3. Retrieval output remains explainable from durable persisted inputs.
4. Follow-on storage/indexing work has disjoint file ownership from contract-shaping work.

# Verification

- `rg -n "semantic|embedding|retrieval|hybrid ranking|source object" docs crates/vel-core crates/vel-storage crates/veld`
- `git diff --check -- docs/tickets/phase-6/041-semantic-memory-contract-lock.md`
