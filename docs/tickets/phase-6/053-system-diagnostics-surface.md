# 053: System Diagnostics Surface

Status: complete

## Dependencies

- 046-semantic-index-profile-diagnostics-api
- 051-semantic-source-kind-diagnostics
- 052-conflict-summary-diagnostics

## Problem

The diagnostics endpoint now exposes semantic source coverage and active conflict pressure, but the web System surface only decoded those fields. Operators should see the compact counts without opening raw API output.

This ticket wires the existing diagnostics endpoint into the System view top stats.

## Non-Goals

- Do not add a new diagnostics route.
- Do not add conflict payload detail to the UI.
- Do not create a new diagnostics dashboard.
- Do not change backend diagnostics semantics.

## Ownership

- `clients/web/src/views/system/SystemView.tsx`: owns the System surface query and top-stat display.
- `clients/web/src/views/system/SystemView.test.tsx`: owns focused rendering coverage.
- `clients/web/src/data/operator.ts`: owns the diagnostics query key.

## Implementation

1. Query `/api/diagnostics` from the System view through the existing operator data loader. **Status: complete.**
2. Display sync status, active workers, semantic source record total, and active conflict total from diagnostics. **Status: complete.**
3. Cover the rendered counts in a focused System view test. **Status: complete.**

## Acceptance Criteria

1. System top stats use diagnostics for sync and worker state. **Status: complete.**
2. System top stats show total semantic source records from `semantic_source_counts`. **Status: complete.**
3. System top stats show total active conflicts from `conflict_summary_counts`. **Status: complete.**
4. Missing diagnostics counts fall back to zero/unknown values instead of failing render. **Status: complete.**

## Verification

- `cd clients/web && npx vitest run src/views/system/SystemView.test.tsx -t "diagnostics"`
- `cd clients/web && npx eslint src/views/system/SystemView.tsx src/views/system/SystemView.test.tsx src/data/operator.ts`
- `cargo fmt --all --check`
- `git diff --check -- clients/web/src/data/operator.ts clients/web/src/views/system/SystemView.tsx clients/web/src/views/system/SystemView.test.tsx docs/tickets/phase-6/053-system-diagnostics-surface.md docs/tickets/phase-6/README.md docs/MASTER_PLAN.md`
