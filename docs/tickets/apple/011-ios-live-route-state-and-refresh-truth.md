---
title: iOS Live Route State And Refresh Truth
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
depends_on:
  - 001-ios-surface-architecture-and-shared-chrome.md
  - 006-ios-feedback-outstanding-web-parity-audit.md
labels:
  - apple
  - ios
  - pairing
  - routing
  - refresh
---

# Context

Pairing and refresh bugs caused the native app to show cached/unavailable state even when live data was present. Some route-resolution tests and UI fixes have landed, but the user-visible truth still needs a focused gate:

- On launch and refresh, iOS should try live local/LAN/trusted routes in the intended order.
- The top chrome should name the connected authority/client when live.
- Cached state should be visibly cached and should not prevent later live route discovery.
- Tailscale should not remain sticky when a reachable local host exists.

# Ownership

- `clients/apple/VelAPI/Sources/VelAPI/EndpointResolver.swift` and related tests: route candidate ordering and stale cache behavior.
- `clients/apple/VelAPI/Sources/VelAPI/VelClient.swift`: refresh/read behavior and route persistence, only if needed.
- `clients/apple/Apps/VeliOS/ContentView.swift` or extracted shell views: visible route/client truth.

# Requirements

1. Launch behavior:
   - clear or ignore stale failed route cache before first live probe
   - prefer trusted LAN/local routes before Tailscale when both exist
   - avoid phone-local loopback routes
2. Refresh behavior:
   - manual refresh and foreground/launch refresh use the same route resolution path
   - successful live route updates active route and authority label
   - failed cached route does not block probing other candidates
3. UI truth:
   - top chrome combines live/cached state with authority/client label
   - `Live` means a successful current read, not merely paired
   - `Cached` includes last successful authority if known, plus an unobtrusive stale hint
   - detailed route errors remain in System diagnostics, not repeated on Now/Threads
4. Pairing:
   - pairing bootstrap stores all useful local routes from the desktop node
   - scope mismatch or permission-upgrade needs should not break basic pairing if the trust boundary allows a limited link
5. Tests:
   - route ordering tests for LAN before Tailscale
   - stale cache clearing/ignore tests
   - UI-facing store tests where practical for live/cached/authority labels

# Non-Goals

- No broad sync protocol redesign.
- No new distributed conflict semantics.
- No historical data inclusion in base refresh.

# Acceptance Criteria

1. With a reachable LAN route and stale Tailscale route present, refresh uses the LAN route and top chrome shows `Live · <authority>`.
2. With no live route reachable, Now/Threads remain usable from cache and System shows detailed route attempts.
3. Scanning/pairing a valid QR/link records all local route candidates provided by the desktop node.
4. Clearing cached route history removes stale discovered URLs without removing trusted pairing identity.
5. Tests cover candidate ordering and stale-cache behavior.

# Verification

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
- Manual or simulator smoke with a configured live LAN route:
  - launch
  - pull-to-refresh Now
  - switch Threads/System
  - verify top chrome and System route diagnostics agree
- `git diff --check -- clients/apple/VelAPI clients/apple/Apps/VeliOS docs/tickets/apple`

# Open Questions

- Should the cached top badge show the last authority label when offline, or should it switch to the iPhone/client label to emphasize offline mode?
- What exact label should be canonical for the desktop authority in UI: hostname, mesh authority label, or paired node display name?

# Implementation Notes

- iOS route display now mirrors resolver priority: trusted LAN routes, configured LAN/base routes, discovered routes, Tailscale, then simulator loopback.
- Pairing/trusted authority refresh keeps all useful non-loopback trusted routes while preserving LAN-before-Tailscale ordering, so a local route does not delete Tailscale fallback.
- The shared top chrome and System status use one effective authority label from live state, cached `Now` mesh state, or trusted pairing state.
- Detailed route failures are shown only under System recovery diagnostics.

# Completed Verification

- `swift test --package-path clients/apple/VelAPI`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build`
