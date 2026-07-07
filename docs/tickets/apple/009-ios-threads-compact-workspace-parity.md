---
title: iOS Threads Compact Workspace Parity
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 003-ios-threads-composer-and-keyboard-ergonomics.md
  - 006-ios-feedback-outstanding-web-parity-audit.md
labels:
  - apple
  - ios
  - threads
  - web-parity
---

# Context

Native Threads has been compacted, but it still needs a dedicated parity pass against web `ThreadView`:

- compact list of threads with filters/search
- selected thread detail and messages as one workspace
- composer attached through the shared dock, not another stacked card
- archived/historical threads accessible when requested, without bloating base refresh

The target is the web compact/mini thread workflow in `clients/web/src/views/threads/ThreadView.tsx`, adapted for native iPhone and iPad.

# Ownership

- `clients/apple/Apps/VeliOS/Views/Threads/`: final home for thread list/detail/message views.
- `clients/apple/Apps/VeliOS/Views/Core/`: reusable message rows and composer primitives.
- `clients/apple/Apps/VeliOS/ContentView.swift`: temporary write scope until extraction lands.
- `clients/apple/VelAPI/Sources/VelAPI`: only if existing thread routes need typed wrappers.

# Requirements

1. Thread list:
   - show active/unarchived threads by default
   - support search/filter modes equivalent to web where data exists: all, unread/continuation, needs review, active, archived
   - make archived/historical access explicit, not part of base refresh
2. Thread detail:
   - show selected thread title, kind/project/lifecycle tags, timestamps, and message count
   - messages live in one scrollable region
   - message rendering should be compact and readable on iPhone
3. Composer:
   - use the shared floating dock for text/voice/capture handoff
   - preserve selected conversation when sending or refreshing
   - optimistic send or pending state where existing APIs support it
4. Remove default duplication:
   - no separate recent messages card when the selected message list is visible
   - no raw selected IDs unless inside diagnostics/debug disclosure
   - no runtime/route cards in the default Threads body
5. iPad:
   - preserve or improve split-list/detail behavior
   - avoid applying iPhone-only compact constraints to iPad split view

# Non-Goals

- No chat protocol redesign.
- No new assistant behavior.
- No automatic loading of all archived history in base refresh.

# Acceptance Criteria

1. iPhone Threads screenshot shows list/detail/message workspace, not stacked diagnostic cards.
2. Selecting a thread updates messages and keeps the composer context attached to that thread.
3. Archived/historical threads are reachable through an explicit filter or disclosure.
4. Keyboard-open screenshot shows the composer is usable and messages can still scroll.
5. No duplicate recent-message section appears below the message list.

# Verification

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- `swift test --package-path clients/apple/VelAPI`
- Simulator screenshots:
  - Threads default
  - selected thread with messages
  - keyboard open
  - archived filter/disclosure if data exists
- Manual smoke: select thread, send or verify disabled empty send, dismiss keyboard.
- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`

# Open Questions

- Should archived threads be a filter chip in the main list, or a separate Apple-style disclosure/list row under Threads?

# Implementation Notes

## 2026-07-07 search/filter and selected-thread composer slice

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Added a native thread search field and segmented filter for `Active`, `Review`, `Archived`, and `All`.
- Keeps archived conversations out of the default `Active` view while making archived access explicit through the filter.
- Preserves the selected conversation in `UserDefaults` so the shared floating dock can submit text to the selected thread.
- Passes the selected conversation ID into `store.submitAssistantEntry(text:conversationID:)` when the dock is on `Threads`.
- Renders the selected thread's full loaded message list instead of truncating the visible workspace to the last five messages.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift clients/apple/Apps/VeliOS/VelApp.swift docs/tickets/apple`

Blocked verification:

- `make apple-build` and generic `xcodebuild` app-target builds fail before Swift compilation because this machine has iOS 26.4 simulator runtimes installed while Xcode reports only the iOS 26.5 SDK/destination requirement.
- Simulator and physical-device screenshots remain required before closeout.
