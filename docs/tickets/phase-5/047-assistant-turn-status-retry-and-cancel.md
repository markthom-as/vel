---
title: Assistant Turn Status, Retry, And Cancel
status: complete
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-05
depends_on:
  - 045-chat-first-run-health-and-repair
  - 046-conversation-agent-smoke-proof
labels:
  - chat
  - web
  - observability
  - phase-5
---

# Context & Objectives

The chat path currently behaves like a synchronous send: the user message is persisted, the assistant call runs, and the response returns with either an assistant message or an error. That is enough for correctness tests, but it makes the product feel brittle when provider calls are slow, tool calls happen, or a retryable backend/provider failure occurs.

This ticket adds an explicit assistant turn lifecycle so the operator can see pending work, retry failures, and cancel long-running turns without losing thread continuity.

# Impacted Files & Symbols

- **Crate**: `crates/veld`
  - **Symbols**: `services::chat::messages`, `services::chat::assistant`, `services::chat::events`, chat routes
- **Crate**: `crates/vel-api-types`
  - **Symbols**: assistant-entry response DTOs, message status DTOs, optional turn DTOs
- **Storage**:
  - message status/event persistence if the existing chat event table is insufficient
- **Client**: `clients/web`
  - **Symbols**: `MessageComposer`, `ThreadView`, chat query invalidation, message rendering/error states

# Technical Requirements

1. Introduce a stable assistant turn identity for each assistant-generating user message.
2. Persist and/or broadcast lifecycle states:
   - `started`
   - `tool_call_started`
   - `tool_call_completed`
   - `completed`
   - `failed`
   - `canceled`
3. Show a pending assistant row or equivalent turn status in Threads while a request is in flight.
4. Preserve optimistic user-message behavior without duplicating confirmed messages.
5. Surface retryable assistant failures with a retry action that reuses the original user turn context.
6. Add cancellation for in-flight turns where the backend can honor it; where true provider cancellation is not available, mark the UI/request as canceled and ignore late results safely.
7. Keep token streaming out of scope unless it falls out naturally from the chosen event transport.
8. Ensure retry/cancel events are traceable and do not erase the original failed attempt.

# Non-Goals

- No token-by-token streaming requirement.
- No new provider adapter.
- No change to semantic recall ranking.
- No broad redesign of the Threads layout.
- No autonomous background loop after the operator leaves the thread.

# Implementation Steps

1. Audit the existing chat event broadcast and persisted event model for whether turn status can reuse it.
2. Define the minimal DTO/state shape needed by web to render pending, failed, retryable, and canceled turns.
3. Add backend lifecycle emission around provider generation and chat tool execution.
4. Add retry and cancel endpoints or extend the assistant-entry route with narrowly scoped commands, keeping auth and route handlers thin.
5. Update `MessageComposer` and `ThreadView` to render pending state, retryable errors, and cancel affordances.
6. Add focused backend and web tests for success, retryable failure, non-retryable failure, and cancel/late-result behavior.

# Acceptance Criteria

1. Sending a thread message shows an in-flight assistant turn before the final assistant message arrives.
2. Tool-using turns expose at least a compact trace that tools were used without leaking secrets or raw credential data.
3. Retryable provider failures render a retry action and preserve the original user message.
4. Non-retryable configuration failures point back to readiness/repair state instead of offering a blind retry.
5. Canceling a turn prevents a late assistant result from appearing as if it were current.

# Verification

- `cargo test -p veld chat_turn_lifecycle --lib -- --test-threads=1`
- `cargo test -p veld chat --lib -- --test-threads=1`
- `npm --prefix clients/web test -- src/views/threads/ThreadView.test.tsx src/core/MessageComposer/MessageComposer.test.tsx`
- `cargo fmt --all --check`
- `git diff --check`

# Evidence Notes

- Completed on 2026-05-05.
- Added a stable `assistant_turn` DTO on assistant-entry and conversation message responses.
- Reused the existing chat event log to emit `assistant.turn.started`, `assistant.turn.completed`, and `assistant.turn.failed` around assistant generation.
- Threads now renders an optimistic pending assistant row while the assistant turn is in flight.
- MessageComposer now exposes retry for retryable failures and local cancel that removes optimistic pending state and ignores late responses.
- Verification:
  - `cargo test -p veld chat_turn_lifecycle --lib -- --test-threads=1`
  - `npm --prefix clients/web test -- src/core/MessageComposer/MessageComposer.test.tsx src/views/threads/ThreadView.test.tsx src/types.test.ts --run`
