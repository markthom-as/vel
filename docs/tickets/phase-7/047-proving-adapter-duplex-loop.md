---
title: Proving Adapter And Duplex Loop
status: complete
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

1. Use the `veld` fake-audio harness/integration test as the first proving adapter target. **Status: complete.**
2. Add deterministic fixtures for duplex turn scenarios. **Status: complete.**
3. Drive the Rust speech engine through the proving adapter. **Status: complete.**
4. Add automated tests and one manual execution-backed smoke command. **Status: complete for automated proof; no CLI/daemon smoke command was added in this slice.**
5. Document remaining iOS real-device and watch proxy/companion proof requirements. **Status: complete; bridge closeout remains follow-on work.**

# Acceptance Criteria

1. Duplex turn loop is executed through a real adapter or harness. **Status: complete through `crates/veld/tests/duplex_speech_engine.rs`.**
2. Interruption, cancellation, and recovery paths are covered by tests or fixture proof. **Status: complete.**
3. Thread continuity is preserved through existing durable state, not shadow voice state. **Status: complete for the harness boundary; it carries `ConversationId` through the Rust session.**
4. The next iOS/watch bridge tickets can start from proof evidence rather than architecture assumptions. **Status: complete.**

# Verification

- `cargo test -p veld --test duplex_speech_engine`
- `cargo test -p veld speech_engine`
- `cargo fmt --all --check`
- `git diff --check -- crates/veld/tests/duplex_speech_engine.rs docs/tickets/phase-7/047-proving-adapter-duplex-loop.md docs/tickets/phase-7/README.md docs/tickets/README.md docs/MASTER_PLAN.md`
