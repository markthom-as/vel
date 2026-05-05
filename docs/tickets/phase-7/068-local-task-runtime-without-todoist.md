# 068 - Local Task Runtime Without Todoist

## Status

Complete

## Problem

Vel must be able to run its task loop from local commitments even when Todoist is not configured, unavailable, or intentionally disconnected.

The commitment and Now task-lane mutation APIs are already local-first, but `/v1/now` returned the empty Now surface when no current context snapshot existed. That made local commitments invisible until another context-producing flow ran, which effectively made the first task loop depend on external sync or evaluation.

## Scope

- Keep Todoist writeback optional and provider-scoped.
- Preserve the existing commitment and Now task-lane contracts.
- Make `/v1/now` project local open commitments through a default context when no current context snapshot exists.
- Make morning-loop task inputs provider-neutral instead of Todoist-only.
- Add focused backend proof that a non-Todoist commitment appears in the Now task lane without any Todoist state.

## Acceptance Criteria

- A local commitment can appear in the Now task lane without Todoist state.
- Due local commitments are included in daily-loop task input summaries.
- The fallback does not persist a fake current context.
- Todoist-specific writeback behavior remains gated to Todoist-sourced commitments.
- Focused backend tests pass.

## Verification Results

- `cargo +1.90.0 fmt --check`
- `cargo +1.90.0 test -p veld get_now_without_current_context_projects_local_commitments --lib -- --nocapture`
- `cargo +1.90.0 test -p veld daily_loop_inputs_include_due_local_commitments --lib -- --nocapture`
- `cargo +1.90.0 test -p veld services::now::tests --lib -- --nocapture`
- `cargo +1.90.0 test -p veld now_endpoint_empty_state_still_surfaces_apple_behavior_source_from_watch_signal --lib -- --nocapture`

Direct `cargo test` without a toolchain override was not usable in this shell because the host default is Rust 1.86.0 and the current dependency set requires Rust 1.88+.
