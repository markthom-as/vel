---
title: Semantic Memory Contract Lock
status: complete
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

# Current Baseline

Vel already ships a local sparse-token semantic-memory baseline:

- `crates/vel-core/src/semantic.rs` owns the domain/transport-neutral semantic record, query, hit, policy, and recall-context structs.
- `crates/vel-storage/src/repositories/semantic_memory_repo.rs` persists records in `semantic_memory_records` and term weights in `semantic_term_weights`.
- `crates/veld/src/services/retrieval.rs` owns retrieval orchestration and recall-context packing.
- `config/examples/semantic-memory-record.example.json` and `config/examples/semantic-query.example.json` are the checked-in parse fixtures.

The current backend is `local_token_overlap_v1` with revision `2026-03-18`. It is a local sparse term-weight backend, not a vector embedding service. Phase 6 should preserve this as the local-first fallback while shaping any future vector backend behind explicit profile/schema decisions.

# Locked Contract For The Next Slice

## Source-Object Set

The Phase 6 source-object set is:

- `Capture`
- `Artifact`
- `Project`
- `Note`
- `TranscriptNote`
- `Thread`
- `Message`
- `Person`

`Artifact` and `Message` were intentionally excluded from the first contract lock until a follow-on ticket named exact storage ownership and provenance fields. That follow-on is complete in `048-message-artifact-semantic-source-contract.md`, with recall inclusion and focus-line provenance closed by tickets `054` and `055`.

## Embedding Profile

The active profile fields are:

- `embedding_model`: `local_token_overlap_v1`
- `embedding_revision`: `2026-03-18`
- `backend_family`: `local_sparse_token_overlap`
- `vector_dimension`: not applicable for this sparse fallback; a future dense/vector backend must define dimension before migration.
- `local_first_fallback`: this sparse backend remains available without hosted services.

Persisted `SemanticMemoryRecord` values must continue to carry `embedding_model` and `embedding_revision`. Backend-family and vector-dimension expansion should happen through a new profile/config contract, not by overloading source IDs or metadata ad hoc.

## Rebuild And Refresh Behavior

The current storage layer already refreshes several records inline when durable inputs change:

- captures
- projects
- notes
- transcript notes
- threads
- people

Capture insertion also enqueues a `processing_jobs` entry. A future background rebuild lane should use `processing_jobs`, but this ticket does not require converting every current inline refresh into asynchronous jobs.

## Retrieval Diagnostics

Retrieval hits must remain explainable from:

- `record_id`
- `source_kind`
- `source_id`
- `lexical_score`
- `semantic_score`
- `combined_score`
- `embedding_model`
- `embedding_revision`
- provenance links such as capture, project, note, transcript, thread, message, person, run, or trace identifiers

The current `SemanticHit` includes scores and provenance. Follow-on diagnostics work should add profile fields only where the current response surface lacks them.

# Ownership

- `vel-core`: owns semantic-memory domain contracts and source-object identifiers.
- `vel-storage`: owns index metadata, migrations, and repository seams after contracts are locked.
- `veld`: owns embedding/rebuild orchestration, retrieval blending, and diagnostics.
- Docs/config schemas: own operator-visible profile and backend contract examples when the boundary stabilizes.

# Technical Requirements

- Preserve the Phase 6 source-object set as captures, artifacts, projects, notes, transcript notes, threads, messages, and people.
- Preserve the current local sparse-token profile as the local-first fallback.
- Define any future vector backend with explicit backend family and vector dimension before migration.
- Keep rebuild/refresh behavior idempotent and keyed by source object plus embedding revision.
- Preserve hybrid ranking diagnostics: lexical score, semantic score, final score, and durable provenance links.
- Define stale/mixed-index behavior before adding a second embedding revision or backend.

# Non-Goals

- No mandatory hosted embedding service.
- No graph expansion beyond the first named source-object set.
- No storage migration until contracts and fixtures are accepted.
- No opaque ranking output without durable source provenance.

# Implementation Steps

1. Audit existing search, artifact, capture, and thread identifiers and choose the source-object set. **Status: complete for the current baseline; message and artifact follow-on is complete.**
2. Draft or update contract docs for semantic records, embedding profiles, rebuild jobs, and retrieval diagnostics. **Status: complete for the current baseline.**
3. Add fixture examples for one indexable object and one hybrid retrieval result. **Status: complete; checked-in examples now include capture, message, and artifact semantic records plus a semantic query.**
4. Identify the first storage migration and service entrypoint that a follow-on implementation ticket would own. **Status: no migration is required for the current sparse fallback; future vector backends need a separate migration ticket.**
5. Update historical ticket `009` only if needed to point to this Phase 6 contract lock as the active prerequisite.

# Acceptance Criteria

1. Future implementation agents do not need to choose source-object semantics, embedding profile fields, rebuild behavior, or ranking diagnostic shape. **Status: complete for the current baseline.**
2. The contract preserves local-first operation and can run without mandatory cloud dependencies. **Status: complete for the current baseline.**
3. Retrieval output remains explainable from durable persisted inputs. **Status: complete for the current baseline.**
4. Follow-on storage/indexing work has disjoint file ownership from contract-shaping work. **Status: complete for the current baseline.**

# Verification

- `rg -n "semantic|embedding|retrieval|hybrid ranking|source object" docs crates/vel-core crates/vel-storage crates/veld`
- `cargo test -p vel-core semantic`
- `cargo test -p vel-storage semantic`
- `cargo test -p veld semantic`
- `git diff --check -- docs/tickets/phase-6/041-semantic-memory-contract-lock.md`
