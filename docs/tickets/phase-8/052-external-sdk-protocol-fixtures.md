---
title: External SDK Protocol Fixtures
status: planned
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

- Define versioned envelopes for launch request, heartbeat, capability request, action request, denial, terminal state, and protocol error.
- Preserve major-version fail-closed behavior and minor-version additive compatibility.
- Add fixture examples for valid, unknown major, unknown message type, missing required field, denied capability, and expired lease.
- Define SDK acceptance gates before adding new helper APIs.
- Keep raw credentials out of SDK payload examples.

# Non-Goals

- No external hosted transport.
- No TypeScript SDK implementation until fixture compatibility and Rust boundary are accepted.
- No broad provider capability exposure.
- No SDK path that bypasses connect lease or sandbox policy.
- No dependency from Idvisor back into Vel.

# Implementation Steps

1. Choose the current crate/file home for protocol fixtures.
2. Add fixture JSON examples and validation expectations.
3. Add follow-on unit-test requirements for envelope versioning and error cases.
4. Update SDK docs only after fixtures prove the public developer contract.

# Acceptance Criteria

1. SDK expansion can proceed from checked-in fixtures rather than prose-only contracts.
2. Protocol validation rejects unknown major versions, unknown message types, and missing required fields.
3. Capability denials and terminal states are represented as first-class protocol outcomes.
4. Examples preserve secret mediation and scoped capability boundaries.

# Verification

- `rg -n "vel_protocol|protocol|agent-sdk|launch_request|heartbeat" crates docs config`
- `git diff --check -- docs/tickets/phase-8/052-external-sdk-protocol-fixtures.md`
