# Sandbox Host ABI

This document defines the deny-by-default ABI boundary for sandboxed WASM agents. It is the authority for the first Component Model host surface; runtime embedding work must preserve this shape instead of inventing new host calls.

## Current Status

Implemented today:

- brokered capability grants, denials, and executions persist broker audit events
- the sandbox host executor consumes decoded ABI envelopes, enforces `allowed_calls`, enforces `max_host_calls`, and fails closed
- sandbox call outcomes are written into run events as `sandbox_call_evaluated` and `sandbox_run_completed`
- `vel run inspect` now prints payloads for sandbox/search diagnostic events so denial reasons are operator-visible
- `runtime_kind: "wasm_guest"` accepts a decoded JSON module spec and executes through the same host-call policy boundary

Still planned:

- direct WASM guest decoding and execution inside wasmtime with the Component Model
- richer operator surfaces beyond existing run inspection
- broader filesystem/network mediation beyond the current explicit call set

## Purpose

Sandboxed modules must not gain ambient host authority. Every host interaction moves through an explicit ABI envelope, a policy allowlist check, and capability mediation for any call that reads state, writes state, or asks for side effects.

The current JSON envelope is the transport-compatible representation of the future Component Model import surface. A future `.wit` file may move into `config/` once runtime embedding starts, but it must preserve the world, calls, and failure semantics below.

## Version

- ABI version: `sandbox_abi/v1`
- Unknown ABI versions fail closed before any host call executes.
- Additive future versions must use a new `abi_version`; they must not reinterpret existing `v1` calls.

## Component World

The first runtime should expose only this host import surface to guests. The `run` export is illustrative of the expected guest entrypoint; Vel controls launch and lifecycle, not the guest.

```wit
package vel:sandbox;

interface host-v1 {
  record host-context {
    abi-version: string,
    module-id: string,
    run-id: string,
    trace-id: string,
  }

  record capability-request {
    capability: string,
    reason: string,
  }

  record action-batch {
    actions-json: string,
  }

  variant host-error {
    denied(string),
    failed(string),
    unsupported(string),
    timeout(string),
  }

  read-context: func(context: host-context, query: string) -> result<string, host-error>;
  read-artifact: func(context: host-context, artifact-id: string) -> result<string, host-error>;
  request-capability: func(context: host-context, request: capability-request) -> result<string, host-error>;
  submit-action-batch: func(context: host-context, batch: action-batch) -> result<string, host-error>;
}

world sandbox-guest-v1 {
  import host: host-v1;
  export run: func() -> result<string, string>;
}
```

The current JSON envelope for each imported call is `SandboxHostCallEnvelope`:

```json
{
  "abi_version": "sandbox_abi/v1",
  "module_id": "wasm_weather_helper",
  "run_id": "run_example_01",
  "trace_id": "trace_example_01",
  "call": {
    "kind": "read_context",
    "query": "now"
  }
}
```

## Host Calls

| Call | Side effects | Capability check | Notes |
| --- | --- | --- | --- |
| `read_context` | read-only | `read:context`, action `read` | Returns a bounded backend-owned context view. It must not expose raw settings, credentials, prompts, or host filesystem paths. |
| `read_artifact` | read-only | `read:artifact`, resource `artifact_id`, action `read` | Reads an already persisted artifact by explicit ID. It must not become a general filesystem read. |
| `request_capability` | audit and policy only | requested capability string, action inferred from the capability prefix | Requests or records a brokered grant/denial. It must not return raw provider credentials or widen guest permissions by itself. |
| `submit_action_batch` | side-effecting | `execute:action_batch`, action `execute` | Submits explicit operator-reviewable actions through the broker. Action payloads are structured JSON values and must not contain secrets. |

Undefined calls, unknown enum variants, filesystem calls, raw network calls, process calls, environment reads, and secret reads are unsupported in `sandbox_abi/v1` and fail closed.

## Policy Shape

The policy contract is `SandboxCapabilityPolicy` and is published in `config/schemas/sandbox-policy.schema.json`, `config/templates/sandbox-policy.template.json`, and `config/examples/sandbox-policy.example.json`.

Required fields:

- `default_mode`: `deny`, `brokered`, or `allow`; production and examples should prefer `brokered` or `deny`
- `allowed_calls`: exact host-call names allowed for this launch
- `filesystem.read_roots`: configured read roots for future mediated filesystem reads; empty means none
- `filesystem.write_roots`: configured write roots; roots must be canonicalized and stay under the declared working directory
- `network.allowed_hosts`: future mediated network allowlist; empty means no guest network
- `resources.max_fuel`: runtime instruction/fuel budget for wasmtime
- `resources.max_memory_bytes`: guest memory ceiling
- `resources.wall_timeout_ms`: wall-clock timeout
- `resources.max_host_calls`: maximum host-call envelopes accepted for the run
- `review_gate`: human-readable policy gate or ticket/review source

`allowed_calls` is checked before capability resolution. A capability grant cannot make an omitted host call callable.

## Mediation Flow

1. The launch request supplies a module, working directory, writable roots, and capability allowlist.
2. The runtime canonicalizes paths and rejects writable roots that escape the working directory.
3. The host loads guest-declared calls, wraps them in `SandboxHostCallEnvelope`, and checks `abi_version`, batch identity, and `max_host_calls`.
4. For each call, the host checks `allowed_calls`.
5. Calls with required authority route through `BrokerService::resolve_capability`.
6. Approved calls execute through brokered host code only.
7. Denied, failed, timed-out, or unsupported calls terminate the run with evidence.

Guests cannot widen filesystem roots, network hosts, host-call names, capability allowlists, or resource limits after launch.

## Evidence Records

Each evaluated call emits `sandbox_call_evaluated` with:

- `trace_id`
- `call_kind`
- `status`: `approved`, `denied`, or `failed`
- `reason`

Each terminal run emits `sandbox_run_completed` with:

- `trace_id`
- `status`: `approved` or `failed`
- `approved_call_count` for all-approved runs
- `reason` for denied, failed, timeout, unsupported, or budget-exceeded runs
- `terminal_reason` when a resource or host-level limit terminates before a single call executes

Capability denials must preserve the broker denial reason. Resource-limit failures should use stable terminal reasons such as `host_call_budget_exceeded`, `timeout`, or `memory_limit_exceeded`.

## Secret Boundary

The ABI never exposes provider tokens, model API keys, operator tokens, environment variables, raw settings JSON, or credential store material. If a guest needs an external operation, it requests a brokered capability and the host performs any credential injection at the narrow execution boundary.

## Published Artifacts

- schema: `config/schemas/sandbox-policy.schema.json`
- schema: `config/schemas/sandbox-host-call.schema.json`
- example: `config/examples/sandbox-policy.example.json`
- example: `config/examples/sandbox-host-call.example.json`
- template: `config/templates/sandbox-policy.template.json`
- template: `config/templates/sandbox-host-call.template.json`
- manifest: `config/contracts-manifest.json`
