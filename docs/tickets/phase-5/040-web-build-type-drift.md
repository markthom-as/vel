---
id: 040
phase: phase-5
status: complete
owner: web
created: 2026-04-28
---

# Web Build Type Drift Repair

## Context

Baseline `make build` succeeded for `cargo build -p veld` and failed in the web build during `tsc -b`. The failures were TypeScript contract drift in existing web surfaces, not a new backend behavior change.

## Scope

- Align `clients/web` compile-time types with the current DTO surfaces for command completion, Now task lanes, settings route fields, cluster bootstrap fixtures, and message fixtures.
- Keep route handlers, backend contracts, and storage untouched.
- Preserve UI resilience for unknown nudge presentation kinds without adding new shipped backend nudge variants.

## Acceptance Criteria

- `make build` succeeds.
- Any focused web tests touched by the repair pass.
- This ticket records the verification command output before closeout.

## Verification

- `npm --prefix clients/web test -- src/core/MessageComposer/MessageComposer.test.tsx src/data/operator.test.ts src/shell/MainPanel/MainPanel.test.tsx src/shell/NudgeZone/NudgeZone.test.tsx src/views/now/nudgeDisplayModel.test.ts` - passed, 77 tests.
- `make build` - passed: `cargo build -p veld`, `npm ci`, and `npm run build`.

Notes:
- `npm ci` reported existing audit findings: 10 vulnerabilities, 6 moderate and 4 high.
- Vite reported existing large chunk warnings for built assets.
