# Phase 7 Ticket Pack: Hybrid Duplex Voice Runtime

This directory owns the current scheduled planning home for the deferred duplex voice line.

## Scope

Phase 7 may shape and implement duplex voice only through the hybrid ownership split:

1. native Apple shells own audio session policy, route changes, permissions, interruptions, and platform I/O
2. portable Rust core owns buffering, resampling, VAD, STT/TTS/LLM orchestration, turn state, cancellation, and conversation policy
3. harness or desktop adapter proof comes before iOS-specific completion claims
4. iOS on-device speech is in scope and requires real-device proof before closeout
5. watch functionality is in scope, with an acceptable first implementation that proxies audio/control through the paired phone while preserving the same engine and conversation semantics

Hosted/cloud control-plane work, direct WASM sandbox implementation, and broad external SDK expansion are not part of this ticket pack.

## Source Material

- `docs/future/hybrid-duplex-voice-runtime-spec.md`
- `.planning/milestones/v0.5.7-hybrid-duplex-voice-runtime/`
- `.planning/milestones/v0.5.7-phases/101-duplex-architecture-lock/`
- `.planning/milestones/v0.5.7-phases/102-rust-speech-engine-spine/`
- `.planning/milestones/v0.5.7-phases/103-proving-adapter-and-duplex-loop/`

Treat those artifacts as source material, not shipped behavior.

## Execution Order

### Wave 1: Reconfirm And Lock

1. `045-duplex-architecture-reconfirmation.md` - complete

### Wave 2: Portable Engine

1. `046-rust-speech-engine-spine.md` - complete

### Wave 3: Proof Before Platform Closeout

1. `047-proving-adapter-duplex-loop.md` - complete

Future tickets may add iOS-native bridge work, watch proxy/companion work, and real-device closeout now that the fake-audio proving adapter demonstrates the portable loop. Those follow-ons still require real-device evidence before closeout.
