---
title: WASM Host ABI Contract
status: delayed
owner: staff-eng
type: architecture
priority: high
created: 2026-04-28
depends_on:
  - 010-wasm-agent-sandboxing
  - 016-capability-broker-secret-mediation
  - 024-machine-readable-schema-and-manifest-publication
labels:
  - veld
  - vel-core
  - wasm
  - sandbox
  - phase-8
---

# Context & Objectives

Historical ticket `010-wasm-agent-sandboxing.md` selected wasmtime with the WebAssembly Component Model. This ticket locks the host ABI and denial evidence before any runtime is embedded.

Roadmap priority note: this ticket is retained as delayed Phase 8 contract work. Phase 7 hybrid duplex voice is the preferred next runtime lane before direct WASM sandbox implementation.

# Ownership

- `vel-core`: owns capability request/denial records and stable host-call concepts.
- `veld`: owns runtime host integration, resource limits, and lifecycle events after the ABI is accepted.
- Config/schema docs: own policy/resource-limit examples and validation expectations.

# Technical Requirements

- Define the WIT world or equivalent ABI contract for the first guest boundary.
- List allowed host calls and explicitly define undefined-call failure behavior.
- Define resource limits: time, memory, filesystem roots, network access, and host-call budget.
- Define capability mediation flow for every side-effecting host call.
- Define evidence records for allowed calls, denied calls, guest errors, timeout, and terminal state.

# Non-Goals

- No direct filesystem or network authority for guests.
- No runtime embedding before ABI fixtures are accepted.
- No guest-controlled permission widening.
- No bypass around the capability broker or policy engine.

# Implementation Steps

1. Draft the host ABI contract and fixture calls.
2. Map each host call to a capability check or explicit no-side-effect classification.
3. Define resource-limit config shape and parse/validation expectations.
4. Create follow-on implementation tickets for runtime embedding and sample module proof.

# Acceptance Criteria

1. A sandbox implementation agent can wire wasmtime without inventing the ABI.
2. Undefined host calls and unsupported capabilities fail closed.
3. Capability-denial evidence is operator-readable and trace-linked.
4. Secret material cannot be exposed to guest payloads by the ABI.

# Verification

- `rg -n "wasm|wasmtime|Component Model|capability|sandbox" docs crates/vel-core crates/veld config`
- `git diff --check -- docs/tickets/phase-8/051-wasm-host-abi-contract.md`
