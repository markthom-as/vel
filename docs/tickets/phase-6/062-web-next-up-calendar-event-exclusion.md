---
title: Web Next Up Calendar Event Exclusion
status: done
surface: web
---

# Web Next Up Calendar Event Exclusion

## Context

The Now page should keep calendar events in calendar-specific surfaces. `NEXT UP` should represent task/commitment work, not upcoming meetings.

The backend already provides task-shaped `next_up_items`, but the web Now view had a fallback that synthesized calendar events into `NEXT UP` when `next_up_items` was empty.

## Scope

- Remove the web fallback that converts upcoming calendar events into `NEXT UP` rows.
- Keep task fallback behavior from `task_lane.next_up`.
- Update the Now view test expectation so calendar events no longer contribute to the `NEXT UP` count.

## Verification

- `npm --prefix clients/web run build`
- `npm --prefix clients/web test -- NowView.test.tsx` is blocked by the local missing embedded Rust bridge runtime before the Now UI renders.
- Browser verification at `http://localhost:5173/`: `KB / Jove chat` remains visible on the page but is not present in the `NEXT UP` section.
