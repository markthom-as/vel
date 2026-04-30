---
title: iOS Feedback Outstanding Web Parity Audit
status: planned
owner: staff-eng
type: audit
priority: high
created: 2026-04-29
depends_on:
  - 001-ios-surface-architecture-and-shared-chrome.md
labels:
  - apple
  - ios
  - ui
  - web-parity
---

# Context

Recent iOS iterations implemented parts of the requested direction, but the feedback is broader than the current partial patches:

- The Now page should follow the mobile web hierarchy and behavior, not only approximate the section order.
- The bottom composer should replace tab navigation as a first-class input and navigation control with voice treated as a primary input mode.
- Threads should feel like the web mini-thread window and message workspace, not stacked cards.
- System should use native Apple settings hierarchy while mapping cleanly to web System groups.
- Live route/client truth must be clear across surfaces; cached state should not masquerade as connected state.

This audit exists so follow-on agents do not treat partial implementation notes in tickets `001` through `005` as closure.

# Web Parity References

- Now surface:
  - `clients/web/src/views/now/NowView.tsx`
  - `clients/web/src/views/now/components/NowNudgeStrip.tsx`
  - `clients/web/src/views/now/components/NowTasksSection.tsx`
  - `clients/web/src/views/now/components/CompactTaskLaneRow.tsx`
- Composer and thread surface:
  - `clients/web/src/core/MessageComposer/MessageComposer.tsx`
  - `clients/web/src/views/threads/ThreadView.tsx`
- System surface:
  - `clients/web/src/views/system/SystemView.tsx`
  - `clients/web/src/views/system/SystemSurfaceLayout.tsx`
  - `clients/web/src/views/system/SystemSidebarNav.tsx`
  - `clients/web/src/views/system/SystemNavigationModel.ts`

# Outstanding Feedback Matrix

| Feedback | Current state | Follow-up ticket |
| --- | --- | --- |
| Top bar should be `Vel` in brand orange, surface name, and live connected client on one line. | Implemented visually in the last slice, but it still needs route truth validation for live/cached transitions and long node names. | `011-ios-live-route-state-and-refresh-truth.md` |
| Now should show compact status, real nudges, active task/lanes, then bottom composer. | Section order and real nudge rendering are partially implemented. Density, row behavior, lane actions, and mobile web metric semantics remain incomplete. | `007-ios-now-operating-queue-web-parity.md` |
| Threads card, capture new commitment, and supporting detail do not belong on Now. | Removed from the primary Now stack, but the remaining Now layout still needs a final mobile-web parity pass. | `007-ios-now-operating-queue-web-parity.md` |
| Nudges should show real nudges. | Native Now now renders backend/local nudge content, but it does not yet match web `NowNudgeStrip` row density, lead orb, action priority, or overflow behavior. | `007-ios-now-operating-queue-web-parity.md` |
| Tasks should use checkbox affordances and lanes like web. | Native Now has `Now`, `Today`, `At risk`, `Completed` groups, but lacks web-equivalent lane mutation, inbox/later/backlog semantics, collapsible groups, and metadata treatment. | `007-ios-now-operating-queue-web-parity.md` |
| Composer should replace the tab bar and use liquid-glass/metaball-style right orbs. | Tab bar is replaced and the dock exists. Shape, hit-testing, morphing behavior, keyboard fit, and intent routing still need a dedicated implementation pass. Duplex voice is intentionally held for later. | `008-ios-floating-composer-liquid-glass-interaction.md` |
| Threads should look like the mini threads window on the Now page. | Native Threads was compacted, but it still needs web mini-mode parity: filter/list behavior, selected thread continuity, message viewport, and composer integration. | `009-ios-threads-compact-workspace-parity.md` |
| System should follow Apple design patterns and be more neat and nested. | Some compact navigation cleanup landed, but System still needs a native grouped settings tree and deeper diagnostic relocation. | `010-ios-system-native-settings-tree.md` |
| Pairing/regression/debug state should not keep showing stale cached/Tailscale truth after local hosts are available. | Routing tests exist, but UI truth and launch/refresh reconciliation need a user-visible verification gate. | `011-ios-live-route-state-and-refresh-truth.md` |

# Required Closeout

This audit is complete when tickets `007` through `011` have either shipped or been explicitly superseded by narrower tickets with the same acceptance coverage.
