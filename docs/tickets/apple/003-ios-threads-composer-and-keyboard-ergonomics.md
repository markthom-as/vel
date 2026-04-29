---
title: iOS Threads Composer And Keyboard Ergonomics
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 001-ios-surface-architecture-and-shared-chrome.md
labels:
  - apple
  - ios
  - threads
  - keyboard
  - composer
---

# Context

The native Threads screen currently stacks runtime, conversation list, selected thread, messages, composer, continuity, recent activity, and recent messages as cards in one scroll view. The composer is a `TextEditor` inside a card, lacks a consistent keyboard dismissal path, and can be pushed into awkward scroll positions by the keyboard and bottom tab bar.

The web target is `clients/web/src/views/threads/ThreadView.tsx` plus `clients/web/src/core/MessageComposer/MessageComposer.tsx`: conversation list, active thread, messages, and composer are distinct but attached parts of one conversation workflow.

# Ownership

- `clients/apple/Apps/VeliOS/Views/Threads/`: owns native Threads layout, conversation list, active thread, message list, and composer.
- `clients/apple/Apps/VeliOS/Views/Core/`: owns reusable composer chrome and message row primitives if shared with voice/capture later.
- `clients/apple/VelAPI/Sources/VelAPI/VelClient.swift`: only if a missing existing helper prevents the UI from using already-shipped companion thread routes.

# Requirements

1. Replace the stacked-card Threads flow with a native conversation workflow:
   - searchable/filterable conversation list
   - selected conversation summary
   - message list
   - composer attached to the bottom safe area
2. Add explicit keyboard management:
   - use `@FocusState` for composer and searchable fields
   - add keyboard toolbar with `Done`
   - support tap/scroll background dismissal
   - avoid hiding Send/Capture/Voice behind the keyboard
3. Use the shared shell-level composer dock instead of placing the composer as a normal scroll card.
4. Keep the message list stable when sending:
   - optimistic local state where already available
   - scroll to newest message after send or selection change
   - preserve selected conversation when refresh completes
5. Remove debug-only content from the default Threads screen:
   - runtime card
   - raw selected ID display
   - recent signal dump
   - duplicated recent messages section when message list is already visible
6. Keep voice and capture entry points reachable but secondary to the composer.
7. Keep archived/historical thread access possible when the user asks for it, but do not load historical archives in the base refresh.

# Non-Goals

- No broad chat protocol redesign.
- No new assistant behavior.
- No watch thread-management expansion.
- No replacement of backend-owned continuation semantics.

# Acceptance Criteria

1. When the keyboard is open, a visible `Done` affordance dismisses it.
2. Send, voice, and capture actions remain reachable while composing.
3. The replacement composer/navigation dock and keyboard do not obscure the active composer.
4. Selecting a conversation loads messages and keeps the list/composer visually attached.
5. There is no duplicate recent-message section below the main message list.
6. The screen matches the web flow conceptually: list/detail/messages/composer, not diagnostics-first cards.

# Verification

- Physical iPhone screenshots from Xcode Devices:
  - Threads with keyboard closed
  - Threads with keyboard open
  - selected conversation with messages
- Manual keyboard checks:
  - tap composer, type, dismiss with Done
  - scroll messages while keyboard is open
  - send a message or verify disabled state for empty composer
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build`
- `git diff --check -- clients/apple/Apps/VeliOS`

# Implementation Notes

## 2026-04-29 first composer cleanup slice

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Removes the default Threads runtime card and raw selected conversation ID text from the main body.
- Removes duplicate recent activity/recent messages sections from the default Threads scroll.
- Moves the composer into a bottom `safeAreaInset` with Send, Voice, Capture, and latest-voice actions.
- Adds interactive scroll keyboard dismissal and a shared keyboard `Done` toolbar.

Verified:

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'generic/platform=iOS' build`

Still outstanding for ticket closeout:

- Physical Threads screenshots with keyboard closed and open.
- Manual composer focus, dismissal, and send/disabled-state checks.
- Follow-up layout pass to make conversation list, selected thread, message list, and composer feel like one attached workflow rather than separate sections.

## 2026-04-29 simulator mini-thread iteration

Simulator screenshot evidence:

- Post-iteration Threads simulator screenshot: `/tmp/vel-ios-threads-final-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Replaced the stacked conversation/list/active/messages cards with one mini-thread window containing selected conversation, thread summary, and recent messages.
- Collapsed voice continuity into a native disclosure row.
- Replaced the oversized bottom `TextEditor` composer with the compact docked composer pattern: first-class voice button, inline text field, and capture/send action.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- `swift test --package-path clients/apple/VelAPI`
- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift`

## 2026-04-29 shared composer dock replacement

Simulator screenshot evidence:

- Threads with the replacement dock: `/tmp/vel-ios-dock-threads-2.png`

Implemented in `clients/apple/Apps/VeliOS/ContentView.swift`:

- Removed the Threads-only bottom composer safe-area inset.
- Uses the shared `FloatingComposerDock` for capture, text entry, voice input, and surface switching.
- Keeps Threads selected through the Liquid Glass orb cluster instead of the native iOS tab bar.

Verified:

- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
