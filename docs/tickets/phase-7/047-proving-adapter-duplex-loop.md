---
title: Proving Adapter And Duplex Loop
status: planned
owner: staff-eng
type: implementation
priority: high
created: 2026-04-28
depends_on:
  - 046-rust-speech-engine-spine
labels:
  - voice
  - adapter
  - validation
  - phase-7
---

# Context & Objectives

This ticket proves the portable duplex loop before iOS/watch bridge work claims completion. The proving adapter may be a harness or desktop adapter, but it must exercise real engine state transitions rather than only compile a skeleton.

# Ownership

- `crates/veld/tests/duplex_speech_engine.rs`: owns deterministic input/output fixtures for the first proving adapter.
- A future CLI or daemon harness command may own the manual smoke surface after the service proof exists.
- Rust speech engine owns turn state, interruption, cancellation, and recovery behavior.
- Apple bridge work, including iOS on-device speech and watch proxy/companion surfaces, remains a follow-on after this proof.

# Technical Requirements

- Drive the speech-engine spine with typed fake PCM/control events.
- Exercise listening, partial speech, interruption, cancellation, recovery, and terminal paths.
- Preserve thread/conversation continuity through existing durable thread state.
- Record enough evidence to distinguish engine proof from iOS real-device proof.
- Define the follow-on iOS bridge and watch proxy/companion acceptance gates.

# Non-Goals

- No iOS real-device closeout claim.
- No watch bridge closeout claim from the proving adapter alone.
- No hosted/cloud runtime requirement.
- No broad assistant redesign beyond the duplex loop seam.

# Implementation Steps

1. Use the `veld` fake-audio harness/integration test as the first proving adapter target.
2. Add deterministic fixtures for duplex turn scenarios.
3. Drive the Rust speech engine through the proving adapter.
4. Add automated tests and one manual execution-backed smoke command.
5. Document remaining iOS real-device and watch proxy/companion proof requirements.

# Acceptance Criteria

1. Duplex turn loop is executed through a real adapter or harness.
2. Interruption, cancellation, and recovery paths are covered by tests or fixture proof.
3. Thread continuity is preserved through existing durable state, not shadow voice state.
4. The next iOS/watch bridge tickets can start from proof evidence rather than architecture assumptions.

# Verification

- `cargo test -p veld duplex`
- `cargo test -p veld speech`
- manual harness command selected by implementation ticket, if a CLI/daemon smoke surface is added
- `git diff --check -- docs/tickets/phase-7/047-proving-adapter-duplex-loop.md`
