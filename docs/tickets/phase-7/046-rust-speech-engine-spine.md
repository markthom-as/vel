---
title: Rust Speech Engine Spine
status: planned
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

- Rust core/backend implementation owns typed audio buffers, resampling/VAD seams, turn state, cancellation, and orchestration state.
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
- No mandatory hosted STT/TTS provider.
- No real-device closeout claim from this ticket alone.

# Implementation Steps

1. Add or update the Rust module skeleton selected by `045`.
2. Implement typed engine state and deterministic transition tests before provider integration.
3. Add buffer/VAD interface seams with fakes suitable for harness proof.
4. Add focused tests for interruption, cancellation, and recovery state.
5. Document any provider, iOS bridge, or watch proxy event boundary needed by the proving adapter.

# Acceptance Criteria

1. Speech-engine state is portable Rust code with deterministic tests.
2. Native session policy remains outside the Rust engine.
3. Turn interruption and cancellation behavior is explicit and test-covered.
4. A follow-on proving adapter can drive the engine without inventing state semantics.

# Verification

- `cargo test -p veld speech`
- `cargo test -p vel-core speech`
- `rg -n "speech|duplex|turn state|barge|cancel" crates clients/apple docs/tickets/phase-7`
- `git diff --check -- docs/tickets/phase-7/046-rust-speech-engine-spine.md`
