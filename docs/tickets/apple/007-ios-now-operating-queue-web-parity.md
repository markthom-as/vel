---
title: iOS Now Operating Queue Web Parity
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 002-ios-now-surface-web-parity-and-scroll-polish.md
  - 006-ios-feedback-outstanding-web-parity-audit.md
labels:
  - apple
  - ios
  - now
  - web-parity
---

# Context

The native Now page now has the right broad ordering, but it still does not match the mobile web operating queue. The web implementation is not just a list of cards; it has specific behavior:

- `NowNudgeStrip` renders compact nudge rows with priority, tags, and actions.
- `NowTasksSection` owns the task queue, metric strip, lane groups, and task actions.
- `NowView` supports task completion/reopen, lane movement, backlog expansion, and nudge-driven task flows.

Native iOS should use Apple interaction patterns, but it should carry the same product model.

# Ownership

- `clients/apple/Apps/VeliOS/Views/Now/`: final destination for Now-specific views after ticket `001`.
- `clients/apple/Apps/VeliOS/Views/Core/`: reusable row, metric, chip, and action primitives.
- `clients/apple/Apps/VeliOS/ContentView.swift`: acceptable temporary write scope while the file extraction remains open.
- `clients/apple/VelAPI/Sources/VelAPI`: only if existing task-lane APIs are missing typed helpers already exposed by the backend.

# Requirements

1. Make the first viewport match mobile web priority:
   - one-line surface chrome
   - real nudge strip
   - task operating queue
   - schedule only after the operating queue
   - no mini Threads card, inline commitment form, or supporting-detail disclosure
2. Rework native `Nudges` to match web `NowNudgeStrip` semantics:
   - render multiple real nudge rows when present
   - show title, summary, kind/urgency, project/source tags when available
   - prioritize actions and make them reachable at thumb size
   - summarize overflow without hiding the top actionable rows
3. Rework native task lanes to match the current web Now hierarchy:
   - task completion progress with completed/base/backlog counts where available
   - status pills for `ACTIVE`, `NEXT`, `INBOX`, `BACKLOG`, and `OVERDUE` when data exists
   - lane groups for `ACTIVE TASK(S)`, `NEXT UP`, `INBOX`, `BACKLOG`, and `COMPLETED` when data exists
   - checkbox/complete affordance on commitment/task rows
   - open-thread affordance when `primary_thread_id` exists
   - optimistic or clearly pending completion state when route support exists
   - no duplicated fallback commitment list outside lane groups
4. Use native interaction equivalents for web drag/drop:
   - iPhone: row menu, swipe action, or explicit move button
   - iPad: drag/drop may be used if it is natural and testable
5. Keep text dense but readable:
   - no clipped dates, route strings, project names, or task titles
   - metadata wraps or moves to secondary lines
   - Dynamic Type at least one step up remains usable

# Non-Goals

- No new backend Now contract unless a missing existing route is proven.
- No broad visual theme redesign.
- No reintroduction of historical/archive payloads into base refresh.

# Acceptance Criteria

1. A screenshot of native Now first viewport shows only surface chrome, real nudges, and the task operating queue before calendar.
2. A screenshot with enough tasks shows at least `ACTIVE TASK(S)` and `NEXT UP` lanes, with checkbox affordances visible.
3. Completing or reopening a supported commitment updates the row state or shows a clear pending/error state.
4. A task with `primary_thread_id` can open Threads.
5. Dynamic Type does not cut off the nudge action buttons or task row title/action controls.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- `swift test --package-path clients/apple/VelAPI`
- Simulator screenshot for Now default viewport.
- Simulator or physical screenshot with Dynamic Type increased one step.
- Manual completion/open-thread smoke if matching data is available.
- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`

# Open Questions

- Should native iPhone support lane movement through swipe/menu controls only, or should we attempt drag/drop parity with the web client?
- Should `INBOX` and `LATER` lanes be shown by default when non-empty, or collapsed behind a `More`/backlog disclosure?

# Implementation Progress

- Added Apple DTO coverage for the web task-lane buckets: `active_items`, `next_up`, `inbox`, `if_time_allows`, and `completed`.
- Native Now now renders `Inbox` and `Later` lane groups when data exists, and includes those buckets in the task metric strip.
- Task lane rows now use compact checkbox and thread icon actions across lanes, plus title/description/tag/due metadata from the backend contract.
- Simulator screenshot captured during verification.
- Added Apple DTO coverage for the web `progress` payload and typed helpers for `/v1/now/task-lane` and `/v1/now/tasks/reschedule-today`.
- Replaced the native-only Tasks card with the current web Now hierarchy: Now overview, real nudge bars, `ACTIVE TASK(S)`, `NEXT UP`, collapsed `INBOX`, collapsed `BACKLOG`, optional `COMPLETED`, then Calendar.
- Removed Now-page local nudge fallback, At Risk/action-item rows, supporting-detail disclosure, and duplicated `next_commitment` fallback so displayed data matches the web task-lane buckets.
- Nudge actions are now tappable: backlog actions expand the native backlog section, thread actions open Threads, and reschedule actions call the backend route.
- Task row completion/reopen and lane movement use the Now task-lane route so the UI refreshes from the returned Now payload.

# Completed Verification

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Simulator screenshot for Now default viewport: `/tmp/vel-ios-ui/ios-now-web-parity-2026-04-29-final.png`
- Simulator screenshot with Dynamic Type increased one step: `/tmp/vel-ios-ui/ios-now-web-parity-dynamic-type-2026-04-29.png`
