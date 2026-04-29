---
title: Watch Duplex Proxy Companion Proof
status: planned
owner: staff-eng
type: implementation
priority: high
created: 2026-04-28
depends_on:
  - 047-proving-adapter-duplex-loop
labels:
  - voice
  - watch
  - companion
  - phase-7
---

# Context & Objectives

Watch voice functionality is in Phase 7 scope, but the first acceptable implementation may proxy capture, playback, and control events through the paired iPhone. This ticket owns that bounded watch companion proof without inventing a watch-local engine or durable watch-only conversation state.

The goal is to prove that VelWatch can participate in the same duplex conversation semantics as iOS and the Rust speech engine, even when the watch acts as an edge control surface.

# Ownership

- `clients/apple/Apps/VelWatch/ContentView.swift`: owns watch capture/control UI, watch-local permission handling where available, haptics, and companion proof evidence.
- `clients/apple/Apps/VeliOS/ContentView.swift`: owns paired-phone proxy behavior only if watch events must relay through the phone for the first proof.
- `clients/apple/VelAPI/Sources/VelAPI/VelClient.swift`: owns Swift client helpers for any shared watch/iOS request path.
- `clients/apple/VelAPI/Tests/VelAPITests/WatchSignalTests.swift` and `WatchSurfaceActionTests.swift`: own focused Swift regression coverage for watch request packaging where applicable.
- `crates/vel-api-types/src/apple.rs`, `crates/veld/src/routes/apple.rs`, and `crates/veld/src/services/apple_voice.rs`: own backend DTO, thin route, and service changes only if the proxy path needs a stable backend contract.
- `crates/vel-core/src/speech.rs` and `crates/veld/src/services/speech_engine.rs`: own shared speech semantics only when the watch proxy exposes a missing portable event.

# Technical Requirements

- Preserve watch as an edge/companion surface, not a policy or planning authority.
- Reuse the same `SpeechClientEvent` semantics and conversation identity used by the iOS/backend bridge.
- Allow the first watch implementation to proxy through iPhone when watch-local speech recognition or playback is constrained.
- Keep unsupported watch follow-through explicit: hand off to iPhone or backend rather than silently forking behavior.
- Record limits of watch-local speech recognition, audio playback, route availability, and paired-phone dependency.
- Keep iOS real-device closeout separate unless both tickets are intentionally implemented together with disjoint proof evidence.

# Non-Goals

- No watch-local durable conversation store.
- No watch-local synthesis, planner, credential, or broad thread-management authority.
- No requirement that the watch host the full duplex engine locally.
- No hosted/cloud STT or TTS requirement.
- No WASM or external SDK work.

# Implementation Steps

1. Audit current VelWatch quick capture and voice code against the Phase 7 speech-event boundary.
2. Choose the smallest proxy path: direct backend submission from watch, paired-phone relay, or a documented split if platform constraints require it.
3. Add focused Swift tests for watch request packaging or proxy client helpers where practical.
4. Add focused Rust tests only if the proxy path introduces backend DTO or service behavior.
5. Run a physical watch or accepted paired-device proof and record whether capture/control is watch-local, phone-proxied, or partially unsupported.
6. Update this ticket with shipped status, exact verification commands, and remaining platform caveats.

# Acceptance Criteria

1. Watch voice/control participates in the shared duplex conversation semantics, at least through paired-phone proxy.
2. No watch-only engine or watch-only conversation truth is introduced.
3. Unsupported watch-local behavior is explicit and handed off instead of silently degraded.
4. Physical watch or accepted paired-device evidence is recorded before this ticket is marked complete.
5. iOS and watch closeout evidence remain distinguishable.

# Verification

- `cargo test -p veld speech_engine`
- `cargo test -p veld --test duplex_speech_engine`
- `swift test --package-path clients/apple/VelAPI`
- physical watch or accepted paired-device run, with evidence recorded in this ticket before closeout
- `git diff --check -- docs/tickets/phase-7/049-watch-duplex-proxy-companion-proof.md`
