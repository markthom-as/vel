---
title: iOS Embedded Bridge Launch I/O Remediation
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-01
depends_on:
  - 049-ios-widget-extension-xpc-fault-remediation.md
labels:
  - apple
  - ios
  - embedded-bridge
  - performance
---

# Context

Runtime diagnostics reported slow-launch and hang-risk warnings for main-thread bundle lookup and dynamic library loading. The iOS app bootstrapped the embedded Rust bridge in `VelApp.init`, which can touch `Bundle.main`, search framework paths, and call `dlopen` before the first screen settles.

# Scope

1. Avoid resolving the embedded Rust bridge during app construction.
2. Keep the same embedded bridge capability contract for capture, voice, linking, cached response helpers, and system diagnostics.
3. Resolve the bridge lazily when a bridge-backed helper or runtime status is actually requested.

# Implementation Notes

- Added `LazyEmbeddedBridgeSurface`, a thread-safe wrapper that preserves the approved bridge configuration while deferring Rust bridge construction.
- Changed `VelAppEnvironment.bootstrap` to install the lazy wrapper instead of constructing `VelEmbeddedRustBridgeSurface` immediately.
- Kept the existing no-op fallback when the Rust bridge is unavailable.

# Verification

- `swift build --package-path clients/apple/Packages/VelAppleModules`
