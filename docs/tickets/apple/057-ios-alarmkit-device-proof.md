---
title: iOS AlarmKit Device Proof
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-05-06
depends_on:
  - 053-ios-alarmkit-wake-loop.md
  - 056-wake-good-morning-briefing.md
labels:
  - apple
  - ios
  - alarmkit
  - device-proof
  - morning
---

# Context

Vel needs real-device proof that a Vel-owned AlarmKit wake alarm can trigger the backend-owned morning loop. A successful proof requires more than installing the app: the AlarmKit stop action must reach `veld`, persist a typed wake signal, open Vel, and hand off the backend morning briefing for speech.

# Scope

1. Wire the AlarmKit stop action to record a backend `wake` day-boundary signal.
2. Wire the AlarmKit snooze action to record a backend `alarm_snoozed` day-boundary signal.
3. On stop, request the backend `morning_briefing` Apple voice turn and store it for app-launch handoff.
4. On app launch, consume the pending wake briefing, switch to `Now`, and speak the backend response.
5. Add a device-proof route URL hook so `devicectl` can configure the iPhone LAN endpoint before the physical alarm test.

# Non-Goals

- Do not read, edit, or delete Apple Clock alarms.
- Do not control Apple Sleep Schedule or Sleep Focus.
- Do not synthesize meeting, task, or weather lines in Swift.
- Do not make the route URL hook a broad settings protocol.

# Acceptance Criteria

1. Device build succeeds with App Intents metadata for the AlarmKit stop and snooze intents.
2. The physical iPhone app can be installed and launched.
3. The physical iPhone can be configured with the Mac LAN `veld` endpoint through `vel://route`.
4. Tapping AlarmKit `Stop` persists a backend `day_boundary:wake` signal with AlarmKit provenance.
5. The app opens and speaks the backend morning briefing after stop.

# Verification

- Build the iOS app for a physical iPhone target.
- Install and launch on the connected physical iPhone.
- Launch once with `vel://route?lan_url=...` to persist the reachable local endpoint.
- Schedule a Vel alarm for a near-future time from `System -> Sleep`.
- Prove the backend signal with `GET /v1/signals?signal_type=day_boundary:wake`.
