---
title: Phone Companion Node Enrollment
status: implemented-pending-manual-revoke-repair-proof
owner: staff-eng
type: architecture-plus-implementation
priority: high
created: 2026-04-28
depends_on: []
labels:
  - ios
  - pairing
  - companion
  - linked-node
  - phase-7
---

# Context & Objectives

Vel needs to pair a phone to a desktop node. The current linking path is node-to-node and assumes both sides can present their own daemon-style node identity. The iOS app currently derives pairing identity from the desktop `ClusterBootstrapData`, which causes phone redemption to present the desktop node ID back to the desktop.

This ticket implements the first real phone companion enrollment path. The phone gets a durable local companion identity, redeems pairing as that phone identity, stores desktop trust state locally, and lets the desktop record the phone as a linked companion. It can run in parallel with the Phase 7 iOS and watch duplex proof tickets because its write boundaries are identity, linking, and trust state rather than speech-engine semantics.

Canonical spec: [phone-companion-node-runtime.md](../../cognitive-agent-architecture/devices/phone-companion-node-runtime.md).

# Ownership

- `docs/cognitive-agent-architecture/devices/phone-companion-node-runtime.md`: owns architecture and contract intent.
- `crates/vel-core/src/linking.rs` or a focused companion module: owns companion identity, trust, scope, and endpoint domain types.
- `crates/vel-api-types/src/linking.rs`: owns stable wire DTOs for phone companion enrollment.
- `crates/veld/src/routes/linking.rs`: owns thin route wiring only.
- `crates/veld/src/services/linking.rs`: owns desktop-side token validation, companion linked-node persistence, and bootstrap artifact generation.
- `crates/vel-storage/src/repositories/linking_repo.rs`: owns persistence only if existing `linked_nodes` shape cannot represent companion metadata safely.
- `clients/apple/VelAPI/Sources/VelAPI`: owns Swift DTOs, request helpers, and Keychain-facing transport integration points.
- `clients/apple/Apps/VeliOS`: owns pairing UX, local identity use, scan/manual entry, and real-device evidence.

# Technical Requirements

1. Add a durable phone-owned node identity.
   - Generate once.
   - Persist in Keychain or the narrowest available secure storage.
   - Do not use desktop `clusterBootstrap.node_id` as the phone node ID.

2. Add explicit companion enrollment semantics.
   - Prefer a named companion enrollment DTO or endpoint over implicit reuse.
   - Keep daemon-to-daemon `/v1/linking/redeem` behavior compatible unless this ticket explicitly updates tests and docs.
   - Return a desktop trust bootstrap artifact the phone can store locally.

3. Store trust and reachability separately.
   - Desktop records the phone as linked/revoked/expired.
   - Phone records the desktop as trusted.
   - Both sides expose last seen or last successful session separately from paired state.

4. Keep scopes strict.
   - Default phone scopes: read context and write safe actions.
   - Repo execution remains disabled by default.
   - Scope escalation requires explicit user-visible confirmation and backend validation.

5. Keep iOS lifecycle constraints explicit.
   - The first implementation must be phone-initiated.
   - Do not require the phone to host an inbound daemon.
   - Offline writes are either blocked with clear UI or queued as bounded requests with provenance.

# Non-Goals

- No full `veld` daemon on iOS.
- No phone-local planner, policy, LLM, tool runner, repo execution, or durable authority store.
- No multi-primary sync conflict implementation.
- No hosted relay or cloud control plane.
- No watch pairing closeout unless a separate ticket records watch-specific proof.

# Implementation Steps

## Slice 1: Contract Lock

1. [x] Add or update Rust domain types for companion identity, node class, and trust bootstrap metadata.
2. [x] Add DTOs for companion enrollment request/response.
3. [x] Add tests for stable serialization and explicit node-class values.
4. [x] Update API/runtime docs if a new endpoint is introduced.

## Slice 2: Desktop Enrollment Service

1. [x] Add a thin route such as `POST /v1/linking/companions/redeem`, or document and test a typed branch of `/v1/linking/redeem`.
2. [x] Validate token code, expiry, one-use state, scopes, companion node ID, and self-pairing.
3. [x] Persist the phone as a linked companion node.
4. [x] Return desktop trust bootstrap artifact and linked node summary.
5. [x] Add focused service and route tests, including no-operator-token companion redemption for newly scanned phones.

## Slice 3: iOS Companion Identity

1. [x] Add phone identity generation and secure persistence.
2. [x] Add Swift tests around request encoding and identity loading where practical.
3. [x] Make iOS redeem pairing with phone identity instead of desktop bootstrap identity.
4. [x] Keep existing thin-client connectivity behavior intact for unpaired use.

## Slice 4: Pairing UX And Status

1. [x] Add or adjust iOS pairing screen to scan or manually enter desktop token.
2. [x] Show desktop identity, granted scopes, and route candidates before or immediately after confirmation.
3. [x] Show paired, reachable, and last synced as distinct states; revoked/repair proof remains part of real-device validation.
4. [x] Add desktop web/CLI copy if needed so operators understand this is phone companion enrollment.
5. [x] Desktop pairing surfaces should render a QR code that encodes a pairing URL with the reachable desktop URL and pairing key, so generated keys can be stronger than manual-only codes.
6. [x] Desktop pairing QR/deep-link payloads include all advertised local routes, not only the primary URL.
7. [x] iOS replaces stale cached discovered routes with the scanned pairing routes before redeeming.
8. [x] iOS fallback pairing-key normalization preserves long `VEL-...` QR keys instead of truncating to the legacy short-code shape.
9. [x] Companion enrollment allows pairing with the token-granted scope subset when the phone asks for broader safe-write access; permission escalation remains a separate renegotiation flow.
10. [x] Companion enrollment returns a scoped companion access token; desktop stores only its hash and exposes a narrow companion read bootstrap instead of widening operator routes.
11. [x] Paired iOS refresh prefers trusted LAN/private authority endpoints ahead of stale cached routes and falls back to companion read bootstrap when LAN operator routes return 401.
12. [x] Companion read bootstrap hydrates fresh `Now` state so the iOS Now page does not keep rendering stale cached availability after pairing succeeds.
13. [x] iOS launch and manual refresh explicitly refresh the cached `Now` payload: operator refreshes use `/v1/now`, while companion refreshes use the companion bootstrap `now`.
14. [x] iOS renders hydrated `Now`, projects, and action items from published store state instead of direct cache reads, so launch/refresh writes repaint `Now` and thread-continuity hints.
15. [x] Companion read routes cover current System worker presence and Threads data (`conversations` and `messages`), while keeping base refresh current-only unless the UI explicitly requests archived history.

## Slice 5: Real-Device Proof

1. [x] Run on a physical iPhone against local desktop `veld`.
2. [x] Pair with token or QR/deep link.
3. [x] Confirm desktop status shows the phone node ID.
4. [x] Confirm phone status shows desktop authority trust.
5. [x] Confirm unreachable state does not imply unpaired.
6. [x] Revoke and record fail-closed behavior at the backend companion authorization boundary. Manual iPhone UI revoke/repair proof remains a closeout caveat until a live device session is available.

# Acceptance Criteria

1. A physical iPhone can pair to a desktop node using a phone-owned node ID.
2. Desktop linked-node status records the phone as a companion and never records a self-link for this flow.
3. Phone stores trusted desktop authority state locally.
4. Existing daemon-to-daemon linking behavior remains covered by tests.
5. Pairing token redemption remains short-lived, one-use, scoped, and fail-closed.
6. Phone pairing does not grant `execute_repo_tasks` by default.
7. Phone pairing can succeed with reduced scopes when the token grants less than the phone requested.
8. UI distinguishes trust from reachability.
9. A paired phone can load desktop Now/System read state over LAN using its companion access token when operator-authenticated routes reject remote LAN requests.
10. Verification evidence includes automated Rust tests, Swift tests where practical, and physical iPhone proof.

# Verification

Required before marking complete:

- `cargo test -p vel-api-types linking`
- `cargo test -p veld linking`
- `cargo test -p vel-storage linking_repo`
- `swift test --package-path clients/apple/VelAPI`
- `swift test --package-path clients/apple/Packages/VelAppleModules --filter NoopEmbeddedLinkingSettingsBridgeTests`
- physical iPhone pairing proof against desktop `veld`
- `cargo test -p veld linking_service_revoked_companion_token_fails_closed_for_read_bootstrap`
- revoke/repair manual iPhone UI proof
- `git diff --check -- docs/cognitive-agent-architecture/devices/phone-companion-node-runtime.md docs/tickets/phase-7/050-phone-companion-node-enrollment.md`

Current real-device evidence:

- `swift test --package-path clients/apple/VelAPI` **(passing; 27 tests, including companion trust, endpoint route ordering, and decoding coverage for current Now/action-item/commitment payload drift)**
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination id=00008150-001243922130401C build` **(passing for the physical iPhone app build)**
- `xcrun devicectl device install app --device 00008150-001243922130401C /Users/jove/Library/Developer/Xcode/DerivedData/Vel-aioxrzplwysuckfabojsmdzczbpu/Build/Products/Debug-iphoneos/VeliOS.app` **(installed on the physical iPhone)**
- `xcrun devicectl device process launch --device 00008150-001243922130401C --terminate-existing --console vel.VeliOS` **(confirmed refresh route order and live companion bootstrap: trusted LAN route `http://192.168.1.66:4130` was tried before Tailscale, health passed, and bootstrap loaded from the companion route)**
- Xcode Devices screenshot `Screenshot 2026-04-29 at 1.29.18 AM.png` **(confirmed VeliOS shows `Live`, authority `vel-mbp`, active route `http://192.168.1.66:4130`, and hydrated Now current-state/thread/nudge data)**
- `cargo test -p veld linking_service_revoked_companion_token_fails_closed_for_read_bootstrap` **(passing; proves a companion token authorizes before revoke, fails closed after revoke, a fresh pairing token repairs the companion link, and the old token remains invalid after repair)**

# Notes For Implementers

- Start from the failing practical behavior: iOS currently redeems with desktop bootstrap identity. Fixing that with a hard-coded phone ID is not sufficient; identity must be durable and local to the phone.
- Do not add new service APIs returning HTTP DTOs from service internals.
- Do not store phone trust state in untyped settings JSON if the slice introduces durable schema-bearing state.
- Keep any new public route rate-limited and narrow.
- If implementation discovers this requires schema changes beyond `linked_nodes`, split the migration as its own committed slice before UI work.
