---
title: Connect Activation Contract
status: planned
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

Historical ticket `006-connect-launch-protocol.md` records the broad connect ambition, but live connect routes were intentionally deny-by-default. This ticket locks the activation contract before any route is opened.

# Ownership

- `veld` routes: own authenticated route activation and error mapping.
- `veld` services: own lifecycle, lease, heartbeat, termination, and capability checks.
- `vel-api-types`: owns transport DTOs and fixture shape.
- `vel-cli`: owns operator-visible connect commands after the backend contract is accepted.

# Technical Requirements

- Define launch, heartbeat, status, denial, lease-expiry, and termination messages.
- Define authentication and capability-scope requirements for each route.
- Define terminal states and run/event evidence for every lifecycle outcome.
- Define fixture requests/responses for allowed launch, denied launch, heartbeat renewal, heartbeat expiry, and termination.
- Preserve deny-by-default behavior for unknown connect routes and unsupported message types.

# Non-Goals

- No route activation before fixtures and denial behavior are accepted.
- No hosted/cloud signalling service.
- No SDK expansion beyond fixture compatibility.
- No raw third-party credentials in launch payloads.

# Implementation Steps

1. Audit current reserved connect routes and CLI stubs.
2. Add or update API contract docs and fixtures for the lifecycle messages.
3. Define service ownership for lease supervision and denial events.
4. Add follow-on implementation boundaries for backend route activation and CLI visibility.

# Acceptance Criteria

1. Route activation can be implemented without inventing payload shape, lifecycle states, or denial semantics.
2. Unknown or unsupported connect requests fail closed.
3. Capability scope is explicit in launch and denial fixtures.
4. Operator-visible errors are deterministic and readable.

# Verification

- `rg -n "connect|lease|heartbeat|deny_undefined_route" crates/veld crates/vel-cli crates/vel-api-types docs/tickets`
- `git diff --check -- docs/tickets/phase-8/050-connect-activation-contract.md`
