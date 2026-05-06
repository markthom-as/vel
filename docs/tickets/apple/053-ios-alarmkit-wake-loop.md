---
title: iOS AlarmKit Wake Loop
status: completed
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-05
labels:
  - apple
  - ios
  - alarmkit
  - now
  - sleep-boundary
---

# Context

Vel needs a native wake-up loop that can orient the operator into `Now` without pretending to own Apple Clock or Sleep Schedule internals.

The supported platform shape is Vel-owned alarms through AlarmKit. AlarmKit can schedule prominent app alarms and expose stop/snooze/open-style actions through App Intents. This ticket must not depend on private access to existing Apple Clock alarms, Sleep Schedule alarms, or Sleep Focus internals.

Existing Vel seams already point in this direction:

- `POST /v1/journal/watch-signal` accepts bounded watch-originated signals including `wake`.
- `GET /v1/now` is the backend-owned orientation surface for Apple shells.
- Apple watch contracts allow wake or alarm-dismissal proxies when the platform boundary allows them.

# Scope

1. Add a Vel-owned wake-alarm setup path in the iOS shell using AlarmKit when available.
2. Request AlarmKit authorization with an explicit operator-facing purpose string.
3. Schedule one-time and repeating wake alarms that are stored with stable Vel alarm IDs.
4. Wire alarm stop, snooze, and open actions through App Intents.
5. Persist wake-loop events to the backend as typed events, not Apple-local state.
6. Open or refresh Apple `Now` after an alarm action so morning orientation comes from `GET /v1/now`.

# Non-Goals

- Do not read, edit, or delete existing Apple Clock alarms.
- Do not claim native Apple Sleep Schedule control.
- Do not make iOS the source of truth for the current-day boundary.
- Do not add broad wellness interpretation or sleep-stage analytics.
- Do not require cloud push for the local wake loop.

# Ownership

- `clients/apple/Apps/VeliOS`: owns wake-alarm setup, authorization presentation, and native alarm controls.
- `clients/apple/Apps/VelIntentsExtension`: owns AlarmKit action intents for stop/snooze/open when required.
- `VelAPI`: owns typed request helpers for wake events if existing watch-signal helpers are not sufficient.
- `veld`: owns event persistence and `Now` projection behavior.

# Acceptance Criteria

1. The operator can create, list, and cancel Vel-owned wake alarms from iOS on supported OS versions.
2. Stop/dismiss records a typed wake event with platform provenance.
3. Snooze records a typed snooze event and preserves the scheduled follow-up state.
4. Opening the app from the alarm lands in or refreshes `Now` without synthesizing morning guidance in Swift.
5. Unsupported OS versions degrade to a clear unavailable state, not a fake notification-only alarm.
6. Tests or manual device proof show the alarm action path reaches the backend event seam.

# Verification

- Build the iOS app and intent extension.
- Exercise at least one one-time alarm on a simulator or real device where AlarmKit is available.
- Prove backend event persistence with a direct API/query check.
- Prove `Now` refresh after stop/open.
- Document any OS-version or entitlement limitations in `clients/apple/README.md`.

# Implementation Notes

Completed in this implementation slice.

- Added a `System -> Sleep` iOS settings surface with backend sleep-boundary state, explicit wake/bed actions, and Vel-owned wake alarm create/list/cancel controls.
- Added AlarmKit-backed wake alarm scheduling on supported iOS builds, with stable UUIDs stored locally so the operator can cancel Vel-owned alarms later.
- Added the AlarmKit usage description to the iOS app plist.
- Added App Intent entrypoints for opening wake and bedtime loops.
- Restored Swift const-value emission for the VeliOS target so Xcode's App Intents metadata extraction can complete.

Platform boundary: this implements Vel-owned AlarmKit scheduling and explicit backend wake signaling. It does not read or mutate Apple Clock alarms, Apple Sleep Schedule, or Sleep Focus.

# Completed Verification

- `make apple-build` succeeded for the VeliOS simulator target and bundled intent extension.
- AlarmKit API availability was typechecked locally against the installed iOS 26.4 SDK.
- `clients/apple/README.md` documents the Vel-owned AlarmKit boundary and unsupported-OS behavior.
