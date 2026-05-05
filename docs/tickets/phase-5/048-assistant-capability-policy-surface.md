---
title: Assistant Capability Policy Surface
status: complete
owner: staff-eng
type: implementation
priority: medium
created: 2026-05-05
depends_on:
  - 046-conversation-agent-smoke-proof
labels:
  - chat
  - capabilities
  - policy
  - web
  - phase-5
---

# Context & Objectives

The assistant prompt and chat tools already encode important limits: Todoist mutation is bounded by SAFE MODE and connectivity, calendar mutation is unavailable, recall should use persisted Vel data, and write/review-gated actions must not be invented. Those limits are currently mostly implicit in backend prompt/tool code and in individual error responses.

This ticket makes the assistant's readable and writable capability boundary visible, testable, and consistent across chat replies, web UI, and operator diagnostics.

# Impacted Files & Symbols

- **Crate**: `crates/veld`
  - **Symbols**: `services::chat::tools::chat_tool_specs`, `services::chat::tools::build_chat_grounding_prompt`, writeback block responses, operator settings
- **Crate**: `crates/vel-api-types`
  - **Symbols**: capability/readiness DTOs if exposed to clients
- **Client**: `clients/web`
  - **Symbols**: `ThreadView`, `MessageComposer`, `SystemProvidersSection`, any assistant capability panel or tooltip
- **Docs**:
  - `docs/user/setup.md`
  - `docs/user/surfaces.md` or nearest current user-facing chat doc

# Technical Requirements

1. Define a typed capability summary for the chat assistant that distinguishes:
   - read-only context tools
   - local recall/search tools
   - writeback tools requiring SAFE MODE/connectivity checks
   - explicitly unsupported actions
   - review-gated supervised execution handoffs
2. Expose the capability summary to the web client without leaking secrets or raw provider config.
3. Render a compact capability/policy surface near chat or System so operators can see what the assistant can read, propose, and mutate today.
4. Keep the assistant prompt aligned with the same capability summary instead of maintaining a separate ad hoc list of limits.
5. Ensure unsupported requests produce truthful, stable responses for:
   - calendar mutation
   - Todoist mutation while SAFE MODE blocks writeback
   - repo/code mutation without an approved execution handoff
   - unknown tool requests
6. Preserve fail-closed behavior for unsupported tools and routes.

# Non-Goals

- No new mutation capability.
- No calendar writeback.
- No broad hosted/cloud control-plane work.
- No bypass around supervised execution handoff review.
- No raw secret or credential exposure.

# Implementation Steps

1. Inventory current chat tools and hard-coded prompt limitations.
2. Add a shared assistant capability summary builder in `veld` services.
3. Reuse that summary in prompt construction and in a client-facing DTO or existing settings/readiness payload.
4. Add web rendering that is compact enough for daily use and detailed enough for debugging blocked actions.
5. Add backend tests for truthful unsupported-action handling and web tests for capability presentation.
6. Update the relevant user doc so operators know which actions are read-only, gated, or unsupported.

# Acceptance Criteria

1. The web UI shows whether chat can read Now/tasks/calendar/recall and whether writeback is currently blocked or enabled.
2. The assistant prompt is generated from the same capability facts exposed to clients.
3. Calendar mutation requests are answered as unsupported, not silently accepted.
4. Todoist mutation requests in SAFE MODE return a blocked/gated outcome that the assistant can explain.
5. Repo/code mutation requests without an approved handoff point to the supervised execution boundary rather than implying direct write access.

# Verification

- `cargo test -p veld chat_capabilities --lib -- --test-threads=1`
- `cargo test -p veld chat --lib -- --test-threads=1`
- `npm --prefix clients/web test -- src/views/threads/ThreadView.test.tsx src/views/system/SystemProvidersSection.test.ts src/types.test.ts`
- `cargo fmt --all --check`
- `git diff --check`

# Evidence Notes

Implemented a shared assistant capability summary in `crates/veld/src/services/chat/capabilities.rs`, reused it in the assistant grounding prompt, and exposed it through the settings payload for the System provider surface.

Verification run on 2026-05-05:

- `cargo test -p veld chat --lib -- --test-threads=1` - passed
- `cargo fmt --all --check` - passed
- `git diff --check` - passed
- `npm --prefix clients/web test -- src/views/system/SystemProvidersSection.test.ts src/core/MessageComposer/MessageComposer.test.tsx src/types.test.ts --run` - passed
