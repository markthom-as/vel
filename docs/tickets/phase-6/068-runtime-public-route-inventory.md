---
title: Runtime Public Route Inventory
status: done
surface: backend, docs, security
---

# Runtime Public Route Inventory

## Context

`docs/api/runtime.md` says the local public surface is limited to health and OAuth callback routes, but the live route groups also expose discovery, linking prompt/redeem, companion bootstrap, companion messages, and companion conversation routes publicly. Operators reviewing exposure from the docs will miss real public routes.

## Scope

- Update runtime API docs to match the current `route_groups.rs` public/operator/worker route classes.
- Clearly distinguish public routes from operator-auth and worker-auth routes.
- Document route-level guard expectations for public linking and companion endpoints.
- Add a lightweight test or static assertion that catches drift in the public route inventory when practical.

## Non-Goals

- Change the public route set unless an explicitly unsafe route is discovered during implementation.
- Add hosted/cloud deployment policy.
- Replace the existing HTTP exposure middleware.

## Verification

- `cargo test -p veld --lib public_route_inventory_is_documented`
- `cargo fmt --all --check`
- `git diff --check -- docs/api/runtime.md crates/veld/src/app/route_groups.rs`
