---
title: Rust Speech Engine Spine
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-04-28
depends_on:
  - 045-duplex-architecture-reconfirmation
labels:
  - voice
  - rust-core
  - speech-engine
  - phase-7
---

# Context & Objectives

After the duplex architecture is reconfirmed, this ticket owns the portable Rust speech-engine seam. The engine should be useful to Apple and non-Apple proving adapters without taking over native audio-session policy, and it must leave enough typed boundary surface for iOS on-device speech and watch-proxied voice control to share the same conversation semantics.

# Ownership

- `crates/vel-core/src/speech.rs`: owns typed audio buffers, client event enums, turn state, cancellation/barge-in commands, terminal state, and deterministic transition tests.
- `crates/veld/src/services/speech_engine.rs`: owns the application-service wrapper, fake VAD/STT/TTS/provider seams for proof, transition event collection, and service tests.
- `crates/veld/tests/duplex_speech_engine.rs`: owns an integration-style proof that `veld` can drive the portable engine without Apple audio-session code.
- Apple clients continue to own native session policy and platform I/O, including iOS speech capture/playback and watch proxy/companion capture/control surfaces.
- Transport DTOs change only if an accepted boundary requires it in the same slice.

# Technical Requirements

- Define typed PCM/audio-buffer input and output boundaries.
- Define turn-state transitions for listening, speaking, interrupted, cancelled, recovering, and terminal states.
- Define cancellation and barge-in behavior without shadow thread state.
- Preserve a client-neutral event boundary for iOS and watch-proxied input/control events.
- Keep provider/STT/TTS calls behind existing model/provider boundaries or explicit interfaces.
- Emit inspectable state transitions suitable for harness proof.

# Non-Goals

- No direct iOS audio-session implementation.
- No direct watch bridge implementation in this Rust spine ticket.
- No changes to `POST /v1/apple/voice/turn` unless the transition test proves an unavoidable shared contract need.
- No mandatory hosted STT/TTS provider.
- No real-device closeout claim from this ticket alone.

# Implementation Steps

1. Add `crates/vel-core/src/speech.rs` and re-export its public domain types from `crates/vel-core/src/lib.rs`. **Status: complete for the core-only first slice.**
2. Implement typed engine state and deterministic transition tests before provider integration. **Status: complete for listening, partial/final transcript, assistant speaking, barge-in, cancellation, recovery, and terminal paths.**
3. Add `crates/veld/src/services/speech_engine.rs` with fake VAD/STT/TTS seams suitable for harness proof, and register it in `crates/veld/src/services/mod.rs`. **Status: complete for the service wrapper and fake audio/transcript seam.**
4. Add focused tests for listening, partial speech, assistant speaking, interruption/barge-in, cancellation, recovery, and terminal state. **Status: complete across `vel-core` and `veld` service tests.**
5. Document any provider, iOS bridge, or watch proxy event boundary needed by the proving adapter. **Status: complete for the current seam: provider and platform bridges should emit `SpeechClientEvent` values into the service wrapper.**

# Acceptance Criteria

1. Speech-engine state is portable Rust code with deterministic tests. **Status: complete in `vel-core`; `veld` now has a service wrapper for proof seams.**
2. Native session policy remains outside the Rust engine.
3. Turn interruption and cancellation behavior is explicit and test-covered. **Status: complete in `vel-core`.**
4. A follow-on proving adapter can drive the engine without inventing state semantics. **Status: complete for the service seam; `047` owns the integration-style proving adapter.**

# Verification

- `cargo test -p vel-core speech`
- `cargo test -p veld speech`
- `rg -n "speech|duplex|turn state|barge|cancel" crates clients/apple docs/tickets/phase-7`
- `git diff --check -- docs/tickets/phase-7/046-rust-speech-engine-spine.md`
