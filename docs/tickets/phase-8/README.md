# Phase 8 Ticket Pack: Supervised External Runtime And SDK Closure

This directory owns the planned Phase 8 follow-through for re-scoped connect and external SDK work. The WASM sandbox host ABI contract is now locked here, but the roadmap still prioritizes Phase 7 duplex voice before direct WASM runtime embedding.

## Scope

Phase 8 may shape and implement delegated-runtime surfaces only when they remain:

1. authenticated by default
2. capability-mediated
3. deny-by-default for unknown routes, tools, host calls, and protocol messages
4. traceable through run/lifecycle evidence
5. local-first by default

Hosted/cloud control-plane work and broad provider expansion are not part of this ticket pack. Duplex voice is now scheduled separately in `docs/tickets/phase-7/`.

## Idvisor Direction

The intended long-term agent surface for Vel is Idvisor, likely exposed as an embedded Zellij workspace in a browser. Phase 8 contracts should keep that path possible by favoring explicit protocol, lease, capability, and surface-embedding boundaries over Vel-specific agent UI assumptions.

Idvisor remains standalone. Vel may later integrate with selected Idvisor crates, protocols, or browser/Zellij surfaces; Idvisor must not depend on Vel.

## Execution Order

### Wave 1: Contract And Fixture Lock

1. `050-connect-activation-contract.md` - baseline shipped
2. `052-external-sdk-protocol-fixtures.md` - baseline shipped

### Contract Wave: WASM Sandbox Boundary

1. `051-wasm-host-abi-contract.md` - baseline shipped

### Future Waves

Future tickets may consume the accepted `052` fixtures to expand SDK helpers or activate broader external routes. The narrow operator-authenticated `/v1/connect/instances` lifecycle is already live and documented; broad `/v1/connect` and `/v1/connect/worker` reservations remain fail-closed. WASM runtime embedding should wait until a future runtime ticket is explicitly prioritized after the duplex voice line.

### Agent-Native CLI Surface

1. `053-agent-native-cli-contract.md` - baseline shipped

This slice adds `vel agent-context`, `vel feedback`, and static `vel-cli` vocabulary guardrails so agents can inspect the live CLI command graph and report friction without remote telemetry by default. Follow-on work remains for uniform `--json` coverage, future async `--wait` ledgers, profiles, and generic artifact delivery.

## Release Gate

1. Connect, SDK, and sandbox ABI work have explicit fixtures/contracts before runtime behavior widens beyond the current operator-authenticated connect baseline.
2. Capability and secret mediation are tested at the boundary where side effects happen.
3. No external runtime can self-escalate permissions or obtain prompt-visible raw credentials.
