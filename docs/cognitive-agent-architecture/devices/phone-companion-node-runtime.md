---
title: Phone Companion Node Runtime
doc_type: spec
status: active
owner: staff-eng
created: 2026-04-28
updated: 2026-04-29
keywords:
  - phone
  - companion
  - pairing
  - linked node
  - trust bootstrap
  - ios
summary: Canonical architecture for pairing an iPhone-class companion runtime to a desktop Vel authority without pretending the phone is a full desktop daemon.
related_files:
  - docs/MASTER_PLAN.md
  - docs/api/runtime.md
  - docs/cognitive-agent-architecture/architecture/cross-surface-core-and-adapters.md
  - docs/cognitive-agent-architecture/architecture/distributed-node-choices.md
  - docs/cognitive-agent-architecture/devices/cross-device-architecture.md
  - docs/tickets/phase-7/050-phone-companion-node-enrollment.md
  - crates/vel-core/src/linking.rs
  - crates/vel-api-types/src/linking.rs
  - crates/veld/src/services/linking.rs
  - clients/apple/Apps/VeliOS/VelApp.swift
---

# Purpose

Define the target architecture for pairing a phone to a desktop Vel authority.

The current linking implementation is useful but has the wrong shape for this use case: it pairs one daemon-style node to another daemon-style node. An iPhone app that only talks to the desktop daemon is not automatically a distinct node. For phone-to-desktop pairing, the phone needs a small companion runtime with its own durable identity and trust state.

# Problem

The shipped iOS pairing path currently obtains `ClusterBootstrapData` from the reachable desktop `veld` and then uses that bootstrap identity when redeeming a pairing token. That means the phone presents the desktop node ID back to the desktop. The backend correctly rejects this as self-pairing.

The product need is different:

- the desktop should remain the primary local authority
- the phone should become a trusted companion participant
- the phone should not need to run a full desktop daemon
- pairing should remain scoped, revocable, explainable, and local-first
- reachability should remain separate from trust

# Decision

Introduce a stripped-down companion node runtime for phone-class clients.

This runtime is not a full `veld` port. It is a portable identity, trust, and sync substrate embedded in the Apple app and backed by platform secure storage.

The phone companion runtime owns:

- stable phone node identity
- local display name and device class metadata
- key material custody through Keychain or platform equivalent
- imported desktop trust artifact
- granted scope state
- endpoint inventory for the desktop authority
- small local outbox/cache for phone-originated capture and commands
- client-initiated session setup to the desktop authority

The phone companion runtime does not own:

- repo execution
- tool runners
- LLM orchestration
- durable planner or policy authority
- broad local storage migrations
- an always-on inbound HTTP server
- multi-primary reconciliation

# Terminology

## Authority Node

The desktop `veld` runtime that owns durable product truth, storage, policy, and execution authority.

## Companion Node

A phone-class runtime participant with stable identity, local secure trust custody, and bounded sync participation.

A companion node is a node because it has durable identity and can originate persisted inputs. It is not a full authority node.

## Thin Client

A shell that talks to an authority but does not hold durable node identity or originate offline state. A browser tab or simple HTTP client remains a thin client.

## Trust Bootstrap Artifact

A signed or otherwise verifiable enrollment payload that lets the companion record the authority identity, routes, granted scopes, expiry, and revocation posture.

## Reachability

The current ability to contact a node over a known route. Reachability is not trust. A paired phone may be offline; a reachable URL may not be trusted.

# Architecture Rules

1. A paired phone must have a phone-owned node ID. It must not redeem as the desktop node ID.
2. Pairing creates trust records. It does not create broad long-lived credentials.
3. Trust, granted scopes, endpoint inventory, last successful session, and current reachability must be modeled separately.
4. The desktop remains the write authority for policy, execution, and canonical daily state.
5. The phone may queue bounded local inputs for later desktop submission, but it must not silently fork desktop-owned truth.
6. iOS lifecycle constraints are first-class. Sync must be phone-initiated or explicitly background-capable; the desktop must not require the phone to host a reachable daemon.
7. Key material and enrollment state belong in platform secure storage, not generic settings JSON.
8. Unknown scopes, unsupported routes, stale artifacts, revoked trust, and identity mismatches fail closed.

# Runtime Shape

## Suggested Crate/Module Shape

Initial work should reuse existing crates before adding new ones.

Preferred order:

1. Add portable domain types to `vel-core/src/linking.rs` or a focused `vel-core/src/companion.rs`.
2. Add transport DTOs to `vel-api-types/src/linking.rs` only when a stable wire contract is needed.
3. Add desktop service orchestration in `crates/veld/src/services/linking.rs` or a focused companion service.
4. Add Swift storage and request helpers under `clients/apple/VelAPI` and `clients/apple/Apps/VeliOS`.

Add a dedicated crate such as `vel-companion-core` only if portable companion logic grows beyond domain types and request packaging.

## Companion Runtime Responsibilities

The embedded phone runtime should expose a small local interface to Swift:

- `load_or_create_phone_identity()`
- `export_phone_enrollment_claim()`
- `import_authority_bootstrap_artifact()`
- `redeem_pairing_token()`
- `trusted_authority_status()`
- `enqueue_capture_or_command()`
- `flush_outbox_to_authority()`
- `revoke_or_forget_authority()`

Swift remains responsible for:

- Keychain access
- Local Network permission prompts
- camera/QR/deep-link UX
- biometric unlock if needed
- app lifecycle and background task scheduling
- user-facing approval and error presentation

# Identity Model

## Phone Node ID

The phone node ID should be generated once per app install/profile and persisted in secure storage.

Recommended form:

```text
phone_<device_class>_<short_random>
```

Examples:

- `phone_iphone_7f3a9c2d`
- `phone_ipad_a83d22b4`

The ID must:

- be stable across app launches
- be unique enough for local trust records
- avoid leaking raw device identifiers
- remain distinct from the desktop `ClusterBootstrapData.node_id`

## Display Name

The phone display name should be user-facing and editable when practical.

Default examples:

- `Jove's iPhone`
- `iPhone companion`

## Key Material

The phone should generate or store a companion signing key in Keychain.

The first implementation may defer signature verification only if the ticket records that limitation and keeps token redemption short-lived, scoped, and revocable. The target state is a signed enrollment claim from the phone and a signed or verifiable bootstrap artifact from the desktop.

# Trust Records

The desktop should store a linked companion record with at least:

- `node_id`
- `node_display_name`
- `node_class`: `phone`
- `status`: `pending`, `linked`, `revoked`, `expired`
- `granted_scopes`
- `linked_at`
- `last_seen_at`
- `last_successful_session_at`
- `preferred_transport_hint`
- `endpoint_inventory`
- `public_key_fingerprint` when available
- `revoked_at` when revoked

The phone should store a trusted authority record with at least:

- `authority_node_id`
- `authority_display_name`
- `granted_scopes`
- `bootstrap_artifact_id`
- `paired_at`
- `expires_at` when applicable
- `last_seen_at`
- `last_successful_session_at`
- `endpoint_inventory`
- `preferred_transport_hint`
- `revocation_state`

# Enrollment Flow

## Manual Token Flow

1. Desktop issues a short-lived pairing token and displays QR/deep-link/manual code.
2. Phone loads or creates its phone node identity.
3. Phone sends redemption request to the desktop with:
   - token code
   - phone node ID
   - phone display name
   - requested scopes
   - optional phone enrollment claim
4. Desktop validates token, scopes, expiry, and non-self node ID.
5. Desktop stores the phone as a linked companion node.
6. Desktop returns a trust bootstrap artifact describing the desktop authority and usable routes.
7. Phone imports the artifact into secure local trust storage.
8. Both sides expose linked status and granted scopes.

## Targeted Prompt Flow

Targeted prompt flow may remain daemon-to-daemon only until the phone can receive a prompt through a stable push, relay, deep link, or local discovery path.

Do not require targeted prompt delivery for the first phone pairing slice.

## QR/Deep-Link Flow

QR and deep-link UX should package only short-lived enrollment material.

The QR payload should not contain broad credentials. It may contain:

- token code or opaque enrollment nonce
- desktop route candidates
- token expiry
- scope summary
- artifact fingerprint

# Wire Contract

The first stable phone enrollment DTO should be explicit rather than overloading existing node-to-node redeem semantics invisibly.

Suggested request:

```json
{
  "token_code": "ABC-123",
  "companion_node_id": "phone_iphone_7f3a9c2d",
  "companion_display_name": "Jove's iPhone",
  "companion_kind": "iphone",
  "requested_scopes": {
    "read_context": true,
    "write_safe_actions": true,
    "execute_repo_tasks": false
  },
  "enrollment_claim": {
    "claim_id": "claim_...",
    "public_key_fingerprint": "sha256:...",
    "issued_at": "2026-04-28T00:00:00Z",
    "signature": "..."
  }
}
```

Suggested response:

```json
{
  "linked_node": {
    "node_id": "phone_iphone_7f3a9c2d",
    "node_display_name": "Jove's iPhone",
    "status": "linked",
    "node_class": "phone"
  },
  "authority_bootstrap_artifact": {
    "trusted_node_id": "desktop_corvid",
    "trusted_node_display_name": "Corvid",
    "preferred_transport_hint": "tailscale",
    "endpoints": []
  }
}
```

Compatibility note: the existing `/v1/linking/redeem` route may keep accepting daemon node redemption. Phone companion enrollment should either add an explicit `/v1/linking/companions/redeem` route or add a clearly named `companion_kind`/`enrollment_claim` branch with tests proving daemon-to-daemon behavior does not regress.

Current implementation note: phone companion enrollment uses the explicit local-public `POST /v1/linking/companions/redeem` route. The route is still token-authenticated by the short-lived pairing key and public linking rate limit, but it does not require a pre-existing desktop operator API token. The daemon-to-daemon `/v1/linking/redeem` route remains compatible. Desktop pairing QR/deep-link payloads include the primary URL, pairing key, route-specific URL parameters, and repeated `route=<kind>|<url>` entries so a phone can retain the full advertised desktop endpoint inventory after pairing. Physical phones must redeem against a non-loopback route such as Tailscale, LAN, or public URL; `localhost` routes are metadata only from the phone's perspective. When iOS opens a pairing URL with advertised routes, it replaces the cached discovered-route list with the scanned route list instead of keeping stale endpoints ahead of the current desktop.

# Scope Semantics

Initial phone scopes should reuse the existing fields:

- `read_context`
- `write_safe_actions`
- `execute_repo_tasks`

Default phone pairing should grant:

- `read_context: true`
- `write_safe_actions: true`
- `execute_repo_tasks: false`

`execute_repo_tasks` should stay off by default for phone companions. Enabling it requires explicit UI copy and backend validation.

# Sync And Offline Behavior

Initial phone sync should be conservative:

- phone may read current bootstrap, Now state, inbox, thread summaries, and linked status from the desktop
- phone may submit capture, voice transcript, quick actions, and safe acknowledged operator decisions
- phone-originated writes should be queued locally if the desktop is unreachable
- queued writes should carry phone node ID, local timestamp, request ID, and provenance
- desktop acceptance should produce normal persisted inputs/events so the final state is explainable from desktop storage

Do not implement multi-primary conflict resolution in the first slice. If the phone can edit data offline, the edit must be narrow enough to replay as an explicit request to the desktop authority.

# Security Requirements

- Store phone private keys and authority trust artifacts in Keychain.
- Do not store decrypted secrets, pairing tokens, or key material in logs, settings JSON, fixtures, screenshots, or test snapshots.
- Pairing tokens must remain short-lived and one-use.
- Redemption must reject:
  - empty or malformed token
  - expired token
  - already redeemed token
  - self-pairing
  - requested scopes outside the issued grant
  - unknown companion kind
  - revoked authority or companion state
- Public enrollment routes must be rate limited and scoped to the minimum path surface.
- Revocation must be visible on both sides when the peer is reachable and must fail closed locally when revocation state is known.

# User Experience Requirements

Desktop should show:

- issue phone pairing token
- QR/deep link/manual code
- expiry countdown
- granted scope summary
- linked phone status
- last seen / last successful session
- revoke action

Phone should show:

- scan or enter code
- desktop identity and routes before confirmation when available
- requested/granted scopes
- paired status
- offline or unreachable state distinct from unpaired
- forget/re-pair action

Do not show `paired` as proof that sync is currently working. Use separate labels such as:

- `Paired`
- `Reachable`
- `Last synced`
- `Needs desktop`
- `Revoked`

# Implementation Slices

## Slice 1: Phone Identity And Local Trust Store

- Add Swift-side phone identity generation and Keychain persistence.
- Add focused tests for stable identity loading and non-leakage where practical.
- No backend behavior changes required except test helpers if needed.

## Slice 2: Desktop Companion Enrollment Endpoint

- Add explicit companion enrollment DTOs.
- Add thin route and service validation.
- Store phone as a linked companion record.
- Return desktop authority bootstrap artifact.
- Cover success, self-pairing rejection, expired token, out-of-scope request, and duplicate redeem.

## Slice 3: iOS Pairing UX

- Stop redeeming with desktop `clusterBootstrap.node_id`.
- Use phone node identity in redeem requests.
- Add scan/manual token UX if not already present.
- Show trust and reachability separately.
- Exercise on a physical iPhone.

## Slice 4: Companion Session And Outbox

- Add phone-originated request IDs and provenance.
- Queue bounded actions locally when unreachable.
- Flush to desktop when reachable.
- Keep desktop as authority for accepted state.

## Slice 5: Revocation And Repair

- Desktop revoke marks phone trust revoked.
- Phone forget clears local trusted authority state.
- Re-pair creates a fresh trust record or explicit renegotiation path.
- UI distinguishes revoked, forgotten, expired, and unreachable states.

# Acceptance Criteria

1. A physical iPhone can pair to a desktop `veld` node using a phone-owned node ID.
2. The desktop records the phone as a linked companion, not as itself.
3. The phone stores desktop trust state locally and can report paired versus reachable status.
4. Pairing remains scoped, short-lived, one-use, and revocable.
5. Existing daemon-to-daemon linking tests still pass or are intentionally updated with a documented contract split.
6. Phone pairing does not grant repo execution by default.
7. Offline phone-originated writes are either unsupported with clear UI or queued as bounded requests with provenance.
8. Real-device iPhone evidence is recorded before closeout.

# Verification Plan

Automated:

- Rust DTO wire-shape tests for new companion enrollment payloads.
- Rust service tests for token redemption, scope validation, self-pairing rejection, revocation, and linked companion persistence.
- Swift tests for phone identity persistence and request encoding where practical.
- Existing linking tests for daemon-to-daemon behavior.

Manual:

- Start desktop `veld`.
- Issue phone pairing token from desktop web or CLI.
- Pair physical iPhone through manual token or QR/deep link.
- Confirm desktop linked-node status shows the phone node ID.
- Confirm phone status shows paired desktop authority.
- Disable network and confirm UI says unreachable, not unpaired.
- Restore network and confirm last successful session updates.
- Revoke from desktop and confirm phone fails closed or visibly requires repair.

# Open Questions

- Should the first endpoint be a new `/v1/linking/companions/redeem` route or a typed branch of `/v1/linking/redeem`?
- Should phone identity be per app install, per iCloud account, or explicitly exportable during device migration?
- Should the first QR payload contain only a token and route hints, or also a signed desktop bootstrap artifact?
- Which background sync paths are acceptable on iOS for the first release?
- Should iPad use the same `phone` companion model or a separate `tablet` node class?

# Non-Negotiable Boundary

The phone companion runtime may be stripped-down, but it must be real enough to own its own identity. A phone that redeems as the desktop node is not paired; it is only a client session against the desktop.
