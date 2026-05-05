---
title: Sleep Boundary Signal Contract
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-05-05
labels:
  - apple
  - backend
  - now
  - sleep-boundary
  - contract
---

# Context

Vel's current-day model is already sleep-relative, but richer bedtime, wake, end-of-day, and sunrise boundary inputs are deferred until the runtime has real signal sources. The Apple wake and bedtime loops need a backend contract before UI work turns into shell-local policy.

This ticket defines the typed signal contract for day-boundary evidence. It should let Apple clients submit wake, bedtime, alarm-dismissal, snooze, and sleep-sample-derived evidence while keeping the backend as the single authority for operator-day rollover and `Now` projection.

# Scope

1. Define a typed day-boundary signal model in the backend layer. **Status: complete.**
2. Include at least these signal kinds:
   - `wake`
   - `bedtime_intent`
   - `alarm_dismissed`
   - `alarm_snoozed`
   - `sleep_sample_observed`
   - `manual_boundary_correction`
3. Preserve provenance fields for platform, device, source API, source reference, and observed timestamp. **Status: complete.**
4. Define precedence rules for explicit operator intent, AlarmKit action events, HealthKit sleep samples, fallback rollover hour, and future sunrise fallback. **Status: complete for explicit wake/bedtime, sleep sample, manual correction, and fallback rollover; sunrise remains future-only metadata.**
5. Expose the resulting current operator-day boundary through `GET /v1/now` or the existing current-context seam. **Status: complete through `Now.sleep_boundary`.**
6. Add focused tests for precedence and correction behavior. **Status: complete.**

# Non-Goals

- Do not implement broad sleep analytics.
- Do not import raw HealthKit samples into the core domain without a bounded adapter contract.
- Do not expose new unauthenticated routes.
- Do not make Apple clients compute day-boundary rollover locally.
- Do not block wake/bedtime event capture on perfect sleep inference.

# Ownership

- `vel-core`: owns domain types and invariants for day-boundary signals if new core types are required.
- `vel-storage`: owns persistence for typed signal records and current boundary state.
- `veld`: owns service logic, route boundaries, and `Now` projection.
- `vel-api-types`: owns transport DTOs only.
- `clients/apple`: owns submission of platform events after the backend contract exists.

# Acceptance Criteria

1. Day-boundary signals are typed and persisted with provenance. **Status: complete.**
2. Backend tests prove explicit bedtime and wake events can move the active operator-day boundary. **Status: complete.**
3. Backend tests prove later HealthKit sleep evidence can support the boundary without silently overriding explicit user correction. **Status: complete.**
4. `GET /v1/now` exposes enough boundary metadata for Apple and web shells to render current-day truth without local inference. **Status: complete.**
5. Existing fallback rollover behavior remains available when no explicit or observed sleep-boundary signal exists. **Status: complete.**
6. Documentation distinguishes shipped behavior from planned Apple platform integration. **Status: complete.**

# Verification

- `cargo test -p veld sleep_boundary --lib`
- `cargo test -p vel-api-types --lib`
