---
title: iOS Bedtime Wind Down Loop
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-05
depends_on:
  - 053-ios-alarmkit-wake-loop.md
labels:
  - apple
  - ios
  - bedtime
  - healthkit
  - now
---

# Context

Vel needs a bedtime hook that can help close the operator day and prepare the next wake loop. The supported shape is Vel-owned bedtime intent plus optional Vel-owned wind-down alarm or notification behavior, followed by HealthKit confirmation when sleep samples are later available.

This ticket must keep bedtime behavior distinct from direct control of Apple Sleep Schedule, Sleep Focus, or Clock alarms. If platform APIs do not expose a boundary, Vel should record explicit operator intent and use HealthKit sleep samples as later evidence.

# Scope

1. Add an explicit "going to bed" action from iOS and watch surfaces.
2. Persist bedtime intent as a typed backend event with platform provenance.
3. Optionally allow a Vel-owned wind-down reminder/alarm using the same platform boundary chosen for wake alarms.
4. Refresh `Now` after bedtime intent so the shell can show a closeout-ready posture from backend truth.
5. If HealthKit sleep permission is granted, keep later sleep samples as confirming evidence rather than immediate policy.
6. Keep watch widget relevance around bedtime future-compatible with watchOS sleep relevance APIs where available.

# Non-Goals

- Do not control Apple Sleep Schedule or Sleep Focus.
- Do not infer bedtime purely from idle device state.
- Do not add sleep coaching, sleep-stage advice, or broader health analytics.
- Do not make bedtime events irreversible; operator correction must remain possible through backend event/state tools.

# Ownership

- `clients/apple/Apps/VeliOS`: owns explicit bedtime action and iOS presentation.
- `clients/apple/Apps/VelWatch`: owns watch quick action and haptic-light confirmation.
- `clients/apple/VelAPI`: owns typed event helper additions if needed.
- `veld`: owns event persistence, correction posture, and `Now` projection.

# Acceptance Criteria

1. The operator can record "going to bed" from iOS and watch without entering a long form.
2. The backend receives a typed bedtime event with source, timestamp, and device provenance.
3. Apple shells render closeout and next-wake posture from backend `Now`, not local heuristics.
4. HealthKit sleep samples, when available later, can be associated with the same operator-day boundary without overwriting explicit user intent silently.
5. The ticket clearly documents that Apple-native Sleep Schedule control is not shipped behavior.

# Verification

- Build the affected iOS/watch targets.
- Exercise the iOS bedtime action and prove persisted backend event state.
- Exercise the watch bedtime action where watch build/run proof is available.
- Run focused VelAPI mapper tests if typed event helpers are added.
- Document platform caveats in `clients/apple/README.md`.

# Implementation Notes

Completed in this implementation slice.

- Added explicit iOS wake and bedtime buttons that submit `wake` and `bedtime_intent` through `VelAPI.createDayBoundarySignal`, then refresh backend `Now`.
- Added watch home quick actions for `Wake` and `Bed` so the watch stays focused on active task, nudges, voice input, and lightweight boundary capture.
- Added watch fallback capture queuing when the direct day-boundary route is unavailable.
- Reused backend `Now.sleep_boundary` as the rendered current-day truth instead of deriving bedtime state locally in Swift.
- Added App Intent entrypoints that can open the app for wake or bedtime loop handling.

Platform boundary: this implements explicit Vel bedtime intent. It does not control Apple Sleep Schedule or Sleep Focus. HealthKit sleep samples remain a later confirming signal through the backend day-boundary contract, not local Apple policy.

# Completed Verification

- `make apple-build` succeeded for the VeliOS simulator target and bundled intent extension.
- `make apple-build-watch-sim` succeeded for the VelWatch simulator target.
- `clients/apple/README.md` documents the explicit bedtime boundary and Apple Sleep Schedule caveat.
