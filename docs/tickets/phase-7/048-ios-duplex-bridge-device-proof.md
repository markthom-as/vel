---
title: iOS Duplex Bridge Real-Device Proof
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-28
depends_on:
  - 047-proving-adapter-duplex-loop
labels:
  - voice
  - ios
  - speech-engine
  - phase-7
---

# Context & Objectives

The fake-audio proving adapter now exercises the portable Rust duplex loop. This ticket owns the next iOS-native bridge slice: connect the existing VeliOS speech capture/playback shell to the shared duplex semantics without moving Apple audio-session policy into Rust.

The goal is a real-device proof that iOS on-device speech can drive the portable speech-engine event boundary while preserving backend-owned conversation truth.

# Ownership

- `clients/apple/Apps/VeliOS/ContentView.swift`: owns iOS UI state, speech permission prompts, microphone capture controls, local playback controls, and real-device evidence collection.
- `clients/apple/VelAPI/Sources/VelAPI/VelClient.swift`: owns any Swift client request helpers needed to submit duplex bridge events to existing backend routes or a ticketed route.
- `crates/vel-api-types/src/apple.rs`: owns transport DTO changes only if the iOS bridge requires a stable wire contract in this slice.
- `crates/veld/src/routes/apple.rs`: owns any route wiring and must stay thin.
- `crates/veld/src/services/apple_voice.rs` and `crates/veld/src/services/speech_engine.rs`: own application orchestration between existing Apple transcript flow and the portable speech engine.
- `crates/vel-core/src/speech.rs`: owns domain semantics only if the real iOS bridge exposes a missing portable event or state invariant.

# Technical Requirements

- Preserve native iOS ownership of `AVAudioSession`, `SFSpeechRecognizer`, permission prompts, route changes, interruption handling, and playback policy.
- Feed iOS speech/control events into the portable `SpeechClientEvent` semantics rather than creating an iOS-only turn model.
- Preserve existing `POST /v1/apple/voice/turn` behavior unless a smaller explicit duplex endpoint/DTO is required and documented in this ticket.
- Keep conversation/thread identity explicit from the iOS surface through backend application logic.
- Prove barge-in, cancellation, recovery, and terminal state from an iOS real-device path or record why a specific path remains harness-only.
- Keep watch proxy work out of this ticket except for any shared DTOs or client helpers explicitly required by both tickets.

# Non-Goals

- No watch implementation or closeout claim.
- No hosted/cloud STT or TTS requirement.
- No Apple-local synthesis, planner, credential, or durable conversation authority.
- No broad redesign of the existing Apple voice UI beyond the minimum duplex bridge proof.
- No WASM or external SDK work.

# Implementation Steps

1. Audit current VeliOS voice capture/playback code and identify the minimum event mapping into the portable speech-engine seam. **Status: in progress; existing VeliOS owns `SFSpeechRecognizer`, `AVAudioSession`, transcript edits, backend voice-turn submission, local response playback, and now emits bounded duplex bridge events from those lifecycle points, including deduplicated partial/final transcript, assistant playback, cancel, barge-in, and recover events.**
2. Add or reuse the smallest backend boundary needed to receive iOS duplex bridge events while preserving route-handler thinness. **Status: in progress; `POST /v1/apple/voice/duplex/events` now batch-applies typed speech events to the portable Rust state machine without persisting durable voice session state.**
3. Add focused Rust tests for any new DTO, route, or service behavior. **Status: in progress; DTO wire shape and event-batch service behavior are covered.**
4. Add focused Swift package tests for request encoding or client helper changes where practical. **Status: in progress; `VelAPI` has matching models, a client helper, and request/response coverage.**
5. Run VeliOS on a physical iPhone and record evidence for listening, partial/final transcript submission, assistant playback, barge-in/cancel, and recovery. **Status: blocked on manual device interaction as of 2026-05-04; targeted install to iPhone `8BE64173-E259-5E0E-BE09-7AC12A2EBD96` succeeded, a prior unlocked launch produced a running `VeliOS` process and a temporary `veld` connection from the phone, but later relaunch attempts were denied while the phone was locked. User-observed voice-flow proof remains required before closeout.**
6. Update this ticket with shipped status, exact verification commands, and any remaining real-device caveats.

# Acceptance Criteria

1. iOS on-device speech remains native-owned but can drive the shared Rust duplex turn semantics.
2. Backend conversation/thread continuity is preserved and visible in code or tests.
3. Barge-in/cancel/recover behavior is proven through the iOS bridge or explicitly split into a follow-up with the reason recorded.
4. Real-device iPhone validation evidence is recorded before this ticket is marked complete.
5. No watch closeout is claimed from this ticket.

# Verification

- `cargo test -p vel-api-types apple_duplex_voice_event_request_uses_stable_tagged_wire_shape` **(passing for the backend DTO wire shape)**
- `cargo test -p veld apple_duplex_event_batch_returns_state_and_flush_evidence` **(passing for the first event-batch service proof)**
- `cargo test -p veld speech_engine` **(passing)**
- `cargo test -p veld --test duplex_speech_engine` **(passing)**
- `swift test --package-path clients/apple/VelAPI --filter AppleDuplexVoiceEventsTests` **(passing for the Swift client helper)**
- `swift test --package-path clients/apple/VelAPI` **(passing)**
- `cargo fmt --all --check` **(passing)**
- `xcodebuild -checkFirstLaunchStatus` **(passing after local Xcode setup was completed)**
- `make apple-build` **(passing for the iOS simulator app target, including the partial/final transcript bridge and playback cancel/recover bridge; real-device iPhone proof remains required before closeout)**
- `make apple-list-devices` **(passing; physical iPhone `8BE64173-E259-5E0E-BE09-7AC12A2EBD96` is visible as available/paired)**
- `APPLE_DEVICE_ID=8BE64173-E259-5E0E-BE09-7AC12A2EBD96 APPLE_WATCH_DEVICE_ID=1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9 make apple-install-devices` **(iOS device build, signing, embedded bridge packaging, install, and launch succeeded after preserving extension bundle identifiers during device builds; manual iPhone voice-flow proof remains required before closeout)**
- `APPLE_DEVELOPMENT_TEAM=XSG3QYM364 APPLE_DEVICE_ID=8BE64173-E259-5E0E-BE09-7AC12A2EBD96 make apple-install-ios-device` **(2026-05-04 targeted iPhone install succeeded for bundle `vel.VeliOS`)**
- `xcrun devicectl device process launch --device 8BE64173-E259-5E0E-BE09-7AC12A2EBD96 --terminate-existing --console vel.VeliOS` **(2026-05-04 succeeded after the phone was unlocked; `xcrun devicectl device info processes --device 8BE64173-E259-5E0E-BE09-7AC12A2EBD96` later showed the app process at `/private/var/containers/Bundle/Application/.../VeliOS.app/VeliOS`)**
- `lsof -nP -iTCP:4130` **(2026-05-04 showed a temporary established connection from the physical phone to local `veld`; later idle/locked checks showed only local clients, so this is connectivity evidence, not voice-flow closeout)**
- `xcrun devicectl device process launch --device 8BE64173-E259-5E0E-BE09-7AC12A2EBD96 --terminate-existing vel.VeliOS` **(2026-05-04 retry blocked with `Unable to launch vel.VeliOS because the device was not, or could not be, unlocked`; unlock/foreground state remains a manual proof prerequisite)**
- iPhone real-device run of `VeliOS`, with evidence recorded in this ticket before closeout
- `git diff --check -- docs/tickets/phase-7/048-ios-duplex-bridge-device-proof.md`
