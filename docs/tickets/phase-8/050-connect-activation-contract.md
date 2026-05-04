---
title: Connect Activation Contract
status: baseline shipped
owner: staff-eng
type: architecture
priority: high
created: 2026-04-28
depends_on:
  - 006-connect-launch-protocol
  - 016-capability-broker-secret-mediation
  - 017-execution-tracing-reviewability
labels:
  - veld
  - vel-api-types
  - vel-cli
  - connect
  - phase-8
---

# Context & Objectives

Historical ticket `006-connect-launch-protocol.md` records the broad connect ambition. The live tree now ships the narrower operator-authenticated `/v1/connect/instances` runtime lifecycle while the older broad `/v1/connect` and `/v1/connect/worker` reservations remain fail-closed.

This ticket now serves as the closeout record for that shipped baseline. Future external SDK or transport expansion must start from `052-external-sdk-protocol-fixtures.md` instead of reopening broad connect promises here.

# Ownership

- `veld` routes: own authenticated route activation and error mapping.
- `veld` services: own lifecycle, lease, heartbeat, termination, and capability checks.
- `vel-api-types`: owns transport DTOs and fixture-compatible response shape.
- `vel-cli`: owns operator-visible connect commands.

# Technical Requirements

- [x] Define launch, heartbeat, status, denial, lease-expiry, and termination messages.
- [x] Define authentication and capability-scope requirements for each route.
- [x] Define terminal states and run/event evidence for every lifecycle outcome.
- [x] Define fixture requests/responses for allowed launch, denied launch, heartbeat renewal, heartbeat expiry, and termination through focused route/service tests.
- [x] Preserve deny-by-default behavior for unknown connect routes and unsupported message types.

# Non-Goals

- No hosted/cloud signalling service.
- No broad `/v1/connect` or `/v1/connect/worker` activation.
- No SDK expansion beyond fixture compatibility.
- No raw third-party credentials in launch payloads.

# Implementation Steps

1. [x] Audit current reserved connect routes and CLI stubs.
2. [x] Add or update API contract docs and fixtures for the lifecycle messages.
3. [x] Define service ownership for lease supervision and denial events.
4. [x] Add follow-on implementation boundaries for backend route activation and CLI visibility.

# Acceptance Criteria

1. [x] Route activation can be implemented without inventing payload shape, lifecycle states, or denial semantics.
2. [x] Unknown or unsupported connect requests fail closed.
3. [x] Capability scope is explicit in launch and denial fixtures.
4. [x] Operator-visible errors are deterministic and readable.

# Current Shipped Surface

- `crates/veld/src/routes/connect.rs` mounts the live lifecycle under `/v1/connect/instances`.
- `crates/veld/src/app/route_groups.rs` mounts connect routes only inside `operator_authenticated_routes`.
- `docs/api/runtime.md` and `docs/api/connect.md` document the live route set, CLI commands, event streams, stdin, heartbeat, attach, lease expiry, termination, and fail-closed unsupported paths.
- `crates/vel-cli/src/commands/connect.rs` exposes the operator CLI inspection/control surface.

# Current Evidence

- `crates/veld/tests/connect_runtime.rs` covers launch/list/heartbeat/inspect/terminate, stdin and persisted output events, SSE replay/tail, attach cursor/path, lease expiry, unsupported runtime denial, and out-of-scope writable-root denial.
- `crates/veld/tests/agent_sdk.rs` proves the SDK reference can launch a guest runtime through the live connect transport and that agent protocol heartbeat/action handling persists connect lease state.
- `crates/veld/tests/thread_runtime_bridge.rs` proves approved execution handoff launch links the origin thread to the active connect run and attach path.
- `crates/veld/src/app/tests.rs` keeps the reserved broad external routes fail-closed with and without auth tokens.

# Remaining Follow-On Work

- Versioned external SDK protocol fixtures and SDK acceptance gates remain planned in `052-external-sdk-protocol-fixtures.md`.
- The direct WASM host ABI contract remains delayed in `051-wasm-host-abi-contract.md`.
- Hosted/cloud signalling remains future-only.

# Verification

- `rg -n "connect|lease|heartbeat|deny_undefined_route" crates/veld crates/vel-cli crates/vel-api-types docs/tickets`
- `cargo test -p veld connect_runtime`
- `cargo test -p veld agent_sdk_flow_launches_guest_runtime_through_live_connect_transport`
- `cargo test -p veld launched_handoff_attaches_connect_run_to_origin_thread`
- `cargo test -p veld future_external_routes`
- `git diff --check -- docs/tickets/phase-8/050-connect-activation-contract.md`
