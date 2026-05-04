---
title: WASM Host ABI Contract
status: complete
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

Roadmap priority note: this ticket closes the host ABI contract only. Phase 7 hybrid duplex voice remains the preferred runtime lane before direct WASM sandbox implementation.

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

1. Draft the host ABI contract and fixture calls. **Status: complete; `docs/cognitive-agent-architecture/agents/sandbox-host-abi.md` now defines the `sandbox_abi/v1` Component Model world and the JSON envelope mapping used by the current decoded executor.**
2. Map each host call to a capability check or explicit no-side-effect classification. **Status: complete; the authority doc maps `read_context`, `read_artifact`, `request_capability`, and `submit_action_batch` to their brokered checks and unsupported-call behavior.**
3. Define resource-limit config shape and parse/validation expectations. **Status: complete; `SandboxResourceLimits` now includes `max_host_calls`, the sandbox policy schema/template/example include it, and the host executor records a terminal failure when a batch exceeds the call budget.**
4. Create follow-on implementation tickets for runtime embedding and sample module proof. **Status: complete for this slice; direct wasmtime embedding and sample module proof remain future Phase 8 runtime work, not part of this contract closeout.**

# Acceptance Criteria

1. A sandbox implementation agent can wire wasmtime without inventing the ABI.
2. Undefined host calls and unsupported capabilities fail closed.
3. Capability-denial evidence is operator-readable and trace-linked.
4. Secret material cannot be exposed to guest payloads by the ABI.

# Verification

- `cargo test -p vel-core sandbox_` **(passing for the policy/example parse contract)**
- `cargo test -p veld services::sandbox::tests` **(passing for host-call budget, deny, and approve evidence)**
- `cargo test -p veld wasm_guest_fails_closed_when_host_call_budget_is_exceeded` **(passing for connect-level host-call budget evidence)**
- `cargo test -p vel-config repo_contracts_manifest_parses` **(passing for manifest registration)**
- `node scripts/verify-repo-truth.mjs` **(passing for manifest-mapped JSON fixture/schema validation)**
- `rg -n "wasm|wasmtime|Component Model|capability|sandbox" docs crates/vel-core crates/veld config`
- `git diff --check -- docs/tickets/phase-8/051-wasm-host-abi-contract.md docs/cognitive-agent-architecture/agents/sandbox-host-abi.md config/schemas/sandbox-policy.schema.json config/templates/sandbox-policy.template.json config/examples/sandbox-policy.example.json config/contracts-manifest.json crates/vel-core/src/sandbox.rs crates/veld/src/services/sandbox.rs crates/veld/src/services/wasm_guest_runtime.rs crates/veld/tests/agent_sdk.rs`
