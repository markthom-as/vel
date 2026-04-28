# 057: System Semantic Source Breakdown

Status: complete

## Dependencies

- 051-semantic-source-kind-diagnostics
- 053-system-diagnostics-surface

## Problem

The diagnostics API exposes semantic memory counts grouped by source kind, but the web System surface only showed the aggregate recall-record count. That made it harder to confirm whether Phase 6 message and artifact indexing were represented without inspecting raw diagnostics.

This ticket keeps the slice operator-facing and read-only: surface the existing diagnostics breakdown in the System top stats without changing backend indexing, ranking, storage, or API contracts.

## Non-Goals

- Do not change semantic indexing behavior.
- Do not change semantic ranking, recall filters, or focus-line provenance.
- Do not add a new diagnostics endpoint or DTO.
- Do not add a storage migration.

## Ownership

- `clients/web/src/views/system/SystemView.tsx`: owns the operator-facing System summary.
- `clients/web/src/views/system/SystemView.test.tsx`: owns the focused diagnostics rendering regression.

## Implementation

1. Format existing `semantic_source_counts` into a compact source-kind detail string. **Status: complete.**
2. Render the detail under the Recall Records top stat when diagnostics are available. **Status: complete.**
3. Preserve the existing unavailable-diagnostics fallback with no stale breakdown text. **Status: complete.**

## Acceptance Criteria

1. The System Recall Records stat still shows the aggregate semantic record count. **Status: complete.**
2. When diagnostics include source-kind counts, the System surface shows a compact source-kind breakdown. **Status: complete.**
3. When diagnostics are unavailable, the System surface still renders fallback values and does not show stale source-kind text. **Status: complete.**

## Verification

- `cd clients/web && npx vitest run src/views/system/SystemView.test.tsx -t "diagnostics"`
- `cd clients/web && npx eslint src/views/system/SystemView.tsx src/views/system/SystemView.test.tsx`
- `cargo fmt --all --check`
- `git diff --check -- clients/web/src/views/system/SystemView.tsx clients/web/src/views/system/SystemView.test.tsx docs/tickets/phase-6/057-system-semantic-source-breakdown.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
