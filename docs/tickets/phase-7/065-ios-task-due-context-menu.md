# 065 - iOS Task Due Context Menu

## Status

Complete

## Problem

The iOS Now task long-press menu can move tasks between local lanes, but it cannot quickly defer a task to tomorrow or remove a stale due date. Changing only the commitment due date is not enough because a task can remain pinned in the current day through explicit Now lane state.

## Scope

- Add a backend Now action that updates or clears a commitment due date and removes the task from explicit current-day lanes.
- Add iOS API/store wiring for that Now action.
- Add long-press menu actions for `Bump to tomorrow` and `Unschedule`.
- Keep these actions available only for commitment task rows.

## Verification

- Add focused backend tests for bumping and unscheduling through the Now route.
- Run the focused backend tests.
- Build VeliOS for the iOS simulator.
