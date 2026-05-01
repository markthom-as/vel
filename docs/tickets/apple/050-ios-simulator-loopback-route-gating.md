---
title: iOS Simulator Loopback Route Gating
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-01
depends_on:
  - 048-ios-endpoint-discovery-fanout-remediation.md
labels:
  - apple
  - ios
  - pairing
  - simulator
  - diagnostics
---

# Context

The iOS simulator logs still showed failed `http://127.0.0.1:4130/v1/health` and `http://localhost:4130/v1/health` requests after the LAN discovery fanout fix. Those requests are useful for daemon development when explicitly desired, but they are misleading noise for normal pairing validation because loopback in the phone simulator is not the paired desktop route.

# Scope

1. Stop adding simulator loopback URLs to normal endpoint candidates by default.
2. Preserve an explicit simulator development escape hatch.
3. Keep real configured, trusted, discovered, and paired LAN/Tailscale routes in the normal candidate list.
4. Ensure an empty candidate list falls back to offline state instead of silently doing nothing.

# Implementation Notes

- Added the `vel_enable_simulator_loopback` user default as an opt-in simulator-only fallback.
- Updated endpoint resolver tests so loopback is absent by default and present only when the flag is set.
- Returned a route-not-configured error from iOS refresh when there are no route candidates, allowing the existing offline fallback path to render cached state cleanly.

# Verification

- `swift test --package-path clients/apple/VelAPI --filter EndpointResolver`
