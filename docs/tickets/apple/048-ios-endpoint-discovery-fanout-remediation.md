---
title: iOS Endpoint Discovery Fanout Remediation
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 011-ios-live-route-state-and-refresh-truth.md
labels:
  - apple
  - ios
  - pairing
  - performance
---

# Context

Simulator logs showed the iOS app producing hundreds of CFNetwork timeout lines during launch and refresh. The app was probing `/v1/discovery/bootstrap` across full private subnet ranges, including Tailnet-style `100.64/10` addresses, on both `4130` and `8443`. That behavior made cached or unreachable route state noisy and expensive, and it could make the app feel frozen even when the UI was not in a hard SwiftUI loop.

# Scope

1. Stop default discovery from sweeping entire private subnets.
2. Keep UDP LAN discovery as the preferred zero-config discovery mechanism.
3. Keep HTTP discovery as a targeted fallback against configured or recently successful hosts only.
4. Prune failed discovered routes from the cache instead of preserving stale route history forever.
5. Replace discovered-route cache contents after a successful refresh so old routes do not drift back into the launch path.
6. Update Apple endpoint docs to describe the new default.

# Implementation Notes

- Added a small cap for cached discovered routes and an even smaller cap for discovered routes included in normal candidate resolution.
- Added discovered-route pruning for failed iOS refresh candidates.
- Changed successful iOS refresh persistence to replace the discovered cache with the current active and advertised routes.
- Replaced the default HTTP fallback sweep with targeted probes based on configured routes and recent discovered routes.
- Kept full subnet HTTP probing behind the debug-only `vel_enable_lan_subnet_probe` defaults flag.
- Stopped treating Tailnet-style `100.64/10` interfaces as subnets eligible for fallback HTTP sweeping.

# Verification

- `swift test --package-path clients/apple/VelAPI --filter EndpointResolverTests`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-discovery-fanout build -quiet`
