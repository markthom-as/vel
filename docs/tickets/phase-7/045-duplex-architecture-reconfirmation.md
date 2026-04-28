---
title: Duplex Architecture Reconfirmation
status: planned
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

# Ownership

- `clients/apple`: owns native audio session policy, permissions, interruption handling, route changes, and platform I/O.
- Rust backend/core crates: own portable speech-engine state, buffers, VAD, orchestration, cancellation, and conversation policy.
- Docs/tickets: own validation gates and proof boundaries.

# Technical Requirements

- Reconfirm the native Apple versus portable Rust ownership split.
- Identify the current files/modules that would own the first Rust speech-engine seam.
- Identify the proof adapter target before iOS-specific work claims completion.
- Define what real-device evidence is required before closeout.
- Preserve thread truth in existing thread/conversation state; no shadow voice-only thread state.

# Non-Goals

- No implementation code in this architecture reconfirmation slice.
- No hosted/cloud voice dependency.
- No watch-first duplex call mode.
- No broad WASM or SDK runtime work.

# Implementation Steps

1. Audit the archived `v0.5.7` architecture, domains, audio pipeline, speech pipeline, platform adapter, validation, and risk docs.
2. Compare those assumptions against current Apple and Rust module structure.
3. Produce a short current-state contract or update this ticket with exact implementation ownership for `046`.
4. List the minimum validation commands and manual proof required before moving from `046` to `047`.

# Acceptance Criteria

1. Current Apple/Rust ownership boundaries are explicit and file/module grounded.
2. The first Rust speech-engine implementation ticket has exact ownership and non-goals.
3. The proving adapter target is chosen before iOS bridge implementation.
4. Real-device proof requirements are explicit before closeout.

# Verification

- `rg -n "voice|speech|audio|duplex|VAD|turn" clients/apple crates docs .planning/milestones/v0.5.7-hybrid-duplex-voice-runtime`
- `git diff --check -- docs/tickets/phase-7/045-duplex-architecture-reconfirmation.md`
