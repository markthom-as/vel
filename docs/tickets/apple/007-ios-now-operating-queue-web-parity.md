---
title: iOS Now Operating Queue Web Parity
status: in_progress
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
3. Rework native `Tasks` to match web `NowTasksSection` behavior:
   - metric strip with completed, remaining/today, and backlog counts where available
   - lane groups for `NOW`, `TODAY`, `INBOX`, `LATER`/backlog, `AT RISK`, and `COMPLETED` when data exists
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

1. A screenshot of native Now first viewport shows only surface chrome, real nudges, and the task operating queue before schedule.
2. A screenshot with enough tasks shows at least `NOW` and `TODAY` lanes, with checkbox affordances visible.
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

# Completed Verification

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
