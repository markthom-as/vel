# 066 - Cross-Surface Task Add/Edit UI

## Status

Complete

## Objective

Add explicit add/edit task UI on the shipped operator surfaces:

- web `Now`
- iPhone/mobile `Now`

The UI must remain a thin shell over backend-owned commitment APIs. Do not introduce client-local task authority or a new task contract.

## Scope

- Add a task creation affordance near the `Now` task lane on web and iPhone.
- Add an edit affordance for existing commitment-backed task rows on web and iPhone.
- Use the existing commitment create/update endpoints and refresh the canonical `Now` read model after mutation.
- Keep task lane movement, completion, due-date context-menu behavior, and backend-owned projection semantics intact.

## Acceptance Criteria

- Web users can add a task from `Now`, submit it, see a success/error state, and get a refreshed task lane.
- Web users can edit commitment metadata supported by the current contract without mutating unsupported text fields.
- iPhone users can add a task from `Now`, submit it, see a success/error state, and get a refreshed task lane.
- iPhone users can edit commitment metadata supported by the current contract without mutating unsupported text fields.
- Unsupported task kinds do not show edit controls.
- Existing task complete/reopen and lane movement behavior keeps working.
- Focused web tests cover the add/edit affordances.
- Apple package/app build is run or the remaining blocker is documented.

## Verification Plan

- `npm --prefix clients/web test -- NowView`
- `npm --prefix clients/web run build`
- `make check-apple-swift`
- `make apple-build`

## Verification Results

- `PATH=/Users/jove/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin:$PATH /Users/jove/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node node_modules/vitest/vitest.mjs run src/views/now/NowView.test.tsx`
- `PATH=/Users/jove/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin:$PATH /Users/jove/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node node_modules/vite/bin/vite.js build`
- `make check-apple-swift`
- `make apple-build`
