# 062 - iOS Simulator Loopback Reachability

## Status

Complete

## Problem

The iOS simulator can submit individual requests to the default `127.0.0.1:4130` client route, but the refresh/reachability resolver does not include loopback routes unless `vel_enable_simulator_loopback` was manually set. That leaves the Now header in cached/offline mode even while local `veld` is healthy.

## Scope

- Default simulator route candidates should include `http://127.0.0.1:4130` and `http://localhost:4130`.
- Physical devices must not receive loopback fallbacks.
- Configured, LAN, discovered, and Tailscale routes should keep their existing precedence ahead of simulator loopback.
- The existing simulator fallback key should remain available as an explicit disable switch for tests or unusual debugging.

## Verification

- `cd clients/apple/VelAPI && swift test --filter EndpointResolverTests`
- Build and run VeliOS on the iPhone Pro Max simulator.
- Confirm the app refreshes against local `veld` without manually setting a base URL.
