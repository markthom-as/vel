# 071 - Composer-Owned Task Creation

Status: completed

## Intent

Adding tasks should happen through the bottom composer on web and mobile instead of a separate Now-surface Add Task button. The task editor remains available for metadata edits on existing commitment-backed rows.

## Scope

- Route plain Now composer submissions to commitment creation before assistant/thread routing.
- Remove standalone task creation affordances from web Now and iOS Now.
- Keep task metadata editing available on both surfaces.
- Preserve local/provider-neutral task creation semantics by using the commitment API directly.

## Verification

- `npm --prefix clients/web test -- --run src/core/MessageComposer/MessageComposer.test.tsx src/shell/MainPanel/MainPanel.test.tsx src/views/now/NowView.test.tsx`
- `make apple-build`
