---
title: Duplex Architecture Reconfirmation
status: complete
owner: staff-eng
type: architecture
priority: high
created: 2026-04-28
depends_on:
  - hybrid-duplex-voice-runtime-spec
labels:
  - voice
  - apple
  - rust-core
  - phase-7
---

# Context & Objectives

The deferred `v0.5.7` packet planned duplex voice but did not execute implementation. This ticket reopens the line safely by reconfirming the architecture against the current codebase before any speech-engine or iOS bridge code changes.

Current-state audit result: Vel already has transcript-first Apple voice routes and client shells, but it does not yet have the portable duplex speech-engine spine. The shipped Apple path is a backend-owned `POST /v1/apple/voice/turn` flow that persists transcripts, delegates supported intents into existing backend services, and keeps thread continuity in shared chat/thread state. Phase 7 should build on that truth rather than replace it with Apple-local policy.

# Ownership

- `clients/apple`: owns native audio session policy, permissions, interruption handling, route changes, and platform I/O.
- Rust backend/core crates: own portable speech-engine state, buffers, VAD, orchestration, cancellation, and conversation policy.
- iOS app/shell: owns on-device speech capture/playback integration, speech permissions, audio routes, and real-device evidence.
- watch app/shell: owns watch operator controls and voice capture/playback surface; an initial watch implementation may proxy through the paired phone instead of hosting the full duplex engine locally.
- Docs/tickets: own validation gates and proof boundaries.

# Current File Ownership

Existing code that Phase 7 must preserve:

- `crates/vel-core/src/apple.rs`: owns current Apple voice turn request/response domain types and surface vocabulary.
- `crates/vel-api-types/src/apple.rs` and `crates/vel-api-types/src/lib.rs`: own current Apple transport DTO mapping and round-trip coverage.
- `crates/veld/src/routes/apple.rs`: owns the thin Apple behavior and voice-turn route handlers.
- `crates/veld/src/services/apple_voice.rs`: owns transcript-first Apple voice application logic, capture persistence, daily-loop delegation, mutation gating, and shared thread continuity.
- `crates/veld/src/services/chat/conversations.rs`, `crates/veld/src/services/chat/messages.rs`, and `crates/vel-storage/src/repositories/chat_repo.rs`: own durable conversation, message, and `call_mode_active` state that duplex mode must reuse instead of shadowing.
- `clients/apple/VelAPI/Sources/VelAPI/Models.swift` and `clients/apple/VelAPI/Sources/VelAPI/VelClient.swift`: own current Swift DTOs and HTTP client calls for Apple voice turns.
- `clients/apple/Apps/VeliOS/ContentView.swift`: owns current iOS push-to-talk speech recognition, local TTS playback, transcript review, and backend voice-turn submission.
- `clients/apple/Apps/VelWatch/ContentView.swift`: owns current watch quick capture, local speech recognition where available, haptic controls, and bounded thread/capture submission.
- `clients/apple/README.md`: owns current Apple shell behavior notes and device verification commands.

New files/modules selected for `046`:

- `crates/vel-core/src/speech.rs`: transport-neutral speech/duplex domain types, PCM buffer descriptors, client event enums, engine state, turn state, cancellation/barge-in commands, and deterministic transition tests.
- `crates/veld/src/services/speech_engine.rs`: application-service wrapper around the core state machine, fake STT/TTS/VAD seams for proof, transition event collection, and service-level tests.
- `crates/veld/tests/duplex_speech_engine.rs`: integration-style proof that the `veld` service can drive the Rust engine without Apple audio-session code.

# Technical Requirements

- Reconfirm the native Apple versus portable Rust ownership split. **Status: complete; see Ownership and Current File Ownership.**
- Identify the current files/modules that would own the first Rust speech-engine seam. **Status: complete; `046` owns `crates/vel-core/src/speech.rs` and `crates/veld/src/services/speech_engine.rs`.**
- Identify the proof adapter target before iOS-specific work claims completion. **Status: complete; `047` should use a `veld` fake-audio harness/integration test before iOS/watch bridge closeout.**
- Define what iOS on-device speech evidence and watch proxy/companion evidence are required before closeout. **Status: complete; see Real-Device And Watch Proof Gates.**
- Preserve thread truth in existing thread/conversation state; no shadow voice-only thread state. **Status: complete; duplex call mode must reuse chat/thread storage and `call_mode_active`.**

# Architecture Decisions

- The first Rust spine lives in `vel-core` and `veld`, not in `clients/apple`. Apple shells submit platform audio/control events through an accepted boundary; they do not own turn policy.
- The `vel-core` speech module owns deterministic state semantics only. It must not call providers, storage, HTTP, Swift, or platform audio APIs.
- The `veld` speech-engine service owns application orchestration and proof seams. It may use fakes for `046`/`047`, but it must emit inspectable transition events and keep conversation identity explicit.
- The current `apple_voice` transcript-first route remains valid for push-to-talk and fallback. Duplex implementation may add a new route later only after the Rust event contract exists.
- Watch support is in scope as an edge/companion surface. The first acceptable watch path may proxy audio/control through iPhone, but it must not fork conversation truth or invent a watch-only engine.
- iOS native code remains the only owner of `AVAudioSession`, speech permissions, route changes, interruptions, and real device audio I/O.

# Real-Device And Watch Proof Gates

Before claiming iOS bridge closeout:

- Build and install `VeliOS` on a physical iPhone.
- Prove microphone permission, speech permission, audio route/interruption handling, speech capture, assistant playback, cancellation, and barge-in against the Rust engine path.
- Show that call mode appends to existing conversation/thread state and toggles or observes `call_mode_active` rather than writing shadow voice-only state.
- Capture the exact device, OS version, daemon route, and smoke command/log evidence in the closing ticket.

Before claiming watch closeout:

- Build and install `VelWatch` on a physical watch or paired-device test path accepted by the ticket.
- Prove watch voice capture/control can either submit through iPhone proxy or use the existing daemon route without hosting independent turn policy.
- Prove haptic/control feedback, transcript provenance, paired-phone fallback behavior, and shared conversation/thread continuity.
- Explicitly record any limits of watch-local speech recognition or audio playback.

# Non-Goals

- No implementation code in this architecture reconfirmation slice.
- No hosted/cloud voice dependency.
- No watch-only engine architecture; watch support should share the same Rust engine and conversation semantics, even when proxied through phone.
- No broad WASM or SDK runtime work.

# Implementation Steps

1. Audit the archived `v0.5.7` architecture, domains, audio pipeline, speech pipeline, platform adapter, validation, and risk docs.
2. Compare those assumptions against current Apple and Rust module structure.
3. Produce a short current-state contract or update this ticket with exact implementation ownership for `046`.
4. List the minimum validation commands and manual proof required before moving from `046` to `047`.
5. Define the follow-on iOS bridge and watch proxy/companion acceptance gates.

All implementation steps are complete for this architecture reconfirmation slice.

# Acceptance Criteria

1. Current Apple/Rust ownership boundaries are explicit and file/module grounded. **Status: complete.**
2. The first Rust speech-engine implementation ticket has exact ownership and non-goals. **Status: complete.**
3. The proving adapter target is chosen before iOS bridge implementation. **Status: complete.**
4. iOS on-device speech and watch proxy/companion proof requirements are explicit before closeout. **Status: complete.**

# Verification

- `rg -n "voice|speech|audio|duplex|VAD|turn" clients/apple crates docs .planning/milestones/v0.5.7-hybrid-duplex-voice-runtime`
- `rg -n "crates/vel-core/src/speech.rs|crates/veld/src/services/speech_engine.rs|duplex_speech_engine|iOS|watch" docs/tickets/phase-7 docs/MASTER_PLAN.md`
- `git diff --check -- docs/tickets/phase-7/045-duplex-architecture-reconfirmation.md docs/tickets/phase-7/046-rust-speech-engine-spine.md docs/tickets/phase-7/047-proving-adapter-duplex-loop.md docs/tickets/phase-7/README.md docs/MASTER_PLAN.md`
