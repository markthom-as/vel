# 056: Semantic Contract Fixture Alignment

Status: complete

## Dependencies

- 041-semantic-memory-contract-lock
- 048-message-artifact-semantic-source-contract
- 054-recall-context-message-artifact-filter
- 055-recall-focus-message-artifact-provenance

## Problem

The original Phase 6 contract lock intentionally excluded `Message` and `Artifact` until a follow-on ticket named storage ownership and provenance fields. That follow-on has shipped, but ticket 041 and the checked-in semantic examples still reflected the older narrower set.

This ticket aligns the contract text and parse fixtures with the current shipped Phase 6 source-object set.

## Non-Goals

- Do not change runtime semantic indexing behavior.
- Do not add a storage migration.
- Do not add a new route or DTO.
- Do not broaden artifact extraction beyond the ticket 048 allowlist.

## Ownership

- `docs/tickets/phase-6/041-semantic-memory-contract-lock.md`: owns the Phase 6 semantic contract summary.
- `config/examples/semantic-memory-*.example.json`: owns checked-in semantic record fixtures.
- `crates/vel-core/src/semantic.rs`: owns fixture parse coverage for transport-neutral semantic contracts.

## Implementation

1. Update ticket 041 to describe the current Phase 6 source-object set. **Status: complete.**
2. Add checked-in message and artifact semantic-record examples. **Status: complete.**
3. Extend parse tests so capture, message, and artifact semantic-record examples stay valid. **Status: complete.**

## Acceptance Criteria

1. Docs no longer imply Message and Artifact are excluded from the shipped Phase 6 semantic set. **Status: complete.**
2. Semantic record fixtures cover capture, message, and artifact provenance IDs. **Status: complete.**
3. Fixture parse tests prove the checked-in examples still match `vel-core` semantic contracts. **Status: complete.**

## Verification

- `cargo test -p vel-core semantic_memory_record_examples_parse`
- `cargo fmt --all --check`
- `git diff --check -- crates/vel-core/src/semantic.rs config/examples/semantic-memory-record.example.json config/examples/semantic-memory-message-record.example.json config/examples/semantic-memory-artifact-record.example.json docs/tickets/phase-6/041-semantic-memory-contract-lock.md docs/tickets/phase-6/056-semantic-contract-fixture-alignment.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
