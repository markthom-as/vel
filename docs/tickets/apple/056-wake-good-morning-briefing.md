---
title: Wake Good Morning Briefing
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-05-05
depends_on:
  - 053-ios-alarmkit-wake-loop.md
  - 055-sleep-boundary-signal-contract.md
labels:
  - apple
  - ios
  - alarmkit
  - morning
  - now
  - voice
---

# Context

The wake alarm loop is useful only if it leads into a spoken operator briefing. The desired behavior is: on wake, Vel says good morning, lists today's meetings, reports overdue items, includes weather when available, and then lets the operator continue into the regular morning loop.

The authority must remain backend-owned. Apple can trigger or speak the result, but it should not synthesize schedule, task, or weather policy locally.

# Scope

1. Make Apple `morning_briefing` return a concise wake briefing from backend `Now`.
2. Include meeting count and next meeting from backend schedule state.
3. Include overdue item count from backend task-lane state.
4. Include a weather line that is explicit when no backend weather source is configured.
5. Keep daily-loop check-ins separate from the initial wake briefing.
6. Preserve the AlarmKit/Sleep Schedule boundary: this ticket does not require private access to Apple Clock or Sleep Schedule.

# Non-Goals

- Do not implement a weather provider in this slice.
- Do not auto-run unproven AlarmKit stop/snooze actions on device.
- Do not move briefing synthesis into Swift.
- Do not replace the daily-loop session flow.

# Ownership

- `veld`: owns the wake briefing content and evidence.
- `VelAPI`: owns transport models already used by Apple voice.
- `clients/apple/Apps/VeliOS`: owns speaking/rendering the backend voice response.

# Acceptance Criteria

1. A `morning_briefing` Apple voice turn says "Good morning" and includes meetings, overdue items, and weather status.
2. The response includes evidence for calendar, overdue, and weather lines.
3. Meeting and overdue counts come from backend `Now`, not Apple-local calculations.
4. If weather is not configured, the spoken line says so plainly.
5. Existing daily-loop APIs remain available for follow-up morning check-ins.

# Completed Verification

- `cargo test -p veld apple_voice_morning_briefing --test app`
- `cargo fmt --all --check`
