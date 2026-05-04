---
title: External SDK Protocol Fixtures
status: baseline shipped
owner: staff-eng
type: architecture
priority: medium
created: 2026-04-28
depends_on:
  - 014-swarm-execution-sdk
  - 050-connect-activation-contract
labels:
  - vel-agent-sdk
  - vel-protocol
  - veld
  - sdk
  - phase-8
---

# Context & Objectives

Historical ticket `014-swarm-execution-sdk.md` defines the broad SDK ambition. This ticket narrows the next safe slice to protocol fixtures and SDK acceptance gates before SDK or transport expansion.

The long-term agent-surface direction is Idvisor integration, likely through an embedded Zellij workspace in a browser. Protocol fixtures should therefore avoid assuming that Vel itself owns the primary agent UI. They should preserve a clean boundary where Vel supplies cognition/runtime context and supervised capability contracts while Idvisor owns the agent workspace surface.

# Ownership

- `vel-protocol` or the existing protocol crate boundary: owns envelope versioning, serialization, and validation fixtures.
- `vel-agent-sdk`: owns client helper acceptance once fixtures are accepted.
- `veld`: owns server-side protocol validation and lifecycle integration after connect contracts are accepted.
- Docs: own developer-facing compatibility and error semantics.

# Technical Requirements

- [x] Define versioned envelopes for launch request, heartbeat, capability request, action request, denial, terminal state, and protocol error.
- [x] Preserve major-version fail-closed behavior and minor-version additive compatibility.
- [x] Add fixture examples for valid, unknown major, unknown message type, missing required field, denied capability, and expired lease.
- [x] Define SDK acceptance gates before adding new helper APIs.
- [x] Keep raw credentials out of SDK payload examples.

# Non-Goals

- No external hosted transport.
- No TypeScript SDK implementation until fixture compatibility and Rust boundary are accepted.
- No broad provider capability exposure.
- No SDK path that bypasses connect lease or sandbox policy.
- No dependency from Idvisor back into Vel.

# Implementation Steps

1. [x] Choose the current crate/file home for protocol fixtures.
2. [x] Add fixture JSON examples and validation expectations.
3. [x] Add follow-on unit-test requirements for envelope versioning and error cases.
4. [x] Update SDK docs only after fixtures prove the public developer contract.

# Acceptance Criteria

1. [x] SDK expansion can proceed from checked-in fixtures rather than prose-only contracts.
2. [x] Protocol validation rejects unknown major versions, unknown message types, and missing required fields.
3. [x] Capability denials and terminal states are represented as first-class protocol outcomes.
4. [x] Examples preserve secret mediation and scoped capability boundaries.

# Current Shipped Surface

- `crates/vel-protocol/src/lib.rs` owns the typed envelope, payload variants, and validation gates.
- `config/examples/external-sdk-protocol-fixtures.example.json` owns the valid and invalid external SDK protocol fixture cases.
- `config/schemas/external-sdk-protocol-fixtures.schema.json` and `config/schemas/swarm-protocol-envelope.schema.json` register the fixture bundle and expanded envelope payload vocabulary.
- `config/contracts-manifest.json` registers the fixture bundle as a checked-in contract example.

# Current Evidence

- The fixture bundle includes valid launch request, heartbeat, capability request, action request, denied capability, expired lease terminal state, and protocol error envelopes.
- The invalid fixture bundle includes unknown major version, unknown message type, and missing required field cases.
- `vel-protocol` validation accepts `vel_protocol/v1` and additive `vel_protocol/v1.x` minor versions while rejecting `vel_protocol/v2`.
- The fixture test checks that the bundle avoids credential-shaped words and that the contract manifest points at the schema.
- `crates/veld/tests/agent_sdk.rs` verifies the live service boundary rejects outbound outcome payloads when they are sent inbound as SDK requests.

# Remaining Follow-On Work

- TypeScript SDK work remains out of scope until a separate ticket consumes these fixtures.
- Hosted/external transport remains out of scope.
- Direct WASM host ABI work remains delayed in `051-wasm-host-abi-contract.md`.

# Verification

- `rg -n "vel_protocol|protocol|agent-sdk|launch_request|heartbeat" crates docs config`
- `cargo test -p vel-protocol`
- `cargo test -p vel-agent-sdk`
- `cargo test -p veld agent_sdk`
- `git diff --check -- docs/tickets/phase-8/052-external-sdk-protocol-fixtures.md`
