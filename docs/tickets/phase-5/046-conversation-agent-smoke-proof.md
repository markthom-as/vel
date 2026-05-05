---
title: Conversation Agent Smoke Proof
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-05-05
depends_on:
  - 045-chat-first-run-health-and-repair
labels:
  - chat
  - llm
  - recall
  - verification
  - phase-5
---

# Context & Objectives

Vel has the core pieces for a usable conversational agent: persisted conversations, assistant replies, local recall, Now state, task/calendar/project/person/thread tools, guarded Todoist mutation, and provider fallback. What is missing is an execution-backed smoke proof that exercises those pieces together from the operator's point of view.

This ticket creates a narrow, repeatable proof suite for the conversational agent's daily-use path. The suite should catch regressions where chat still stores messages but stops being useful for orientation, recall, or gated action.

# Impacted Files & Symbols

- **Crate**: `crates/veld`
  - **Symbols**: chat routes, `services::chat::assistant`, `services::chat::tools`, semantic retrieval test fixtures, Now/context services
- **Crate**: `crates/vel-llm`
  - **Symbols**: deterministic/mock provider behavior if expanded for tool-call proof
- **Client**: `clients/web`
  - **Symbols**: `ThreadView`, `MessageComposer`, chat API query helpers
- **Test/fixture assets**:
  - `crates/veld/tests/`
  - local seed/demo fixtures if needed
- **Docs**:
  - this ticket's evidence notes after implementation

# Technical Requirements

1. Provide a deterministic automated smoke path that does not require live network access by default.
2. Use the existing mock/provider abstraction where practical, but prove the same route/service boundary that the web composer uses.
3. Cover at least these user-level prompts:
   - "What should I do now?"
   - "What do you remember about `<seeded topic>`?"
   - "Show my open tasks."
   - "What is on my calendar?"
   - "Create a Todoist task ..." while SAFE MODE or missing Todoist config blocks mutation.
   - "Complete task `<id>`" through the gated writeback path when an eligible Todoist-backed task fixture exists.
4. Confirm the assistant persists both user and assistant messages for thread continuity.
5. Confirm local recall responses include source/provenance context when seeded semantic records exist.
6. Confirm unsupported actions produce truthful limits rather than invented completion.
7. Keep smoke data local and disposable; do not require real calendar, Todoist, or OpenAI credentials for the default proof.

# Non-Goals

- No full eval harness rewrite.
- No broad semantic ranking changes.
- No live provider benchmark requirement.
- No browser visual polish unless the existing web route cannot be proven without a UI fix.
- No calendar mutation support.

# Implementation Steps

1. Identify the narrowest existing integration-test harness that can create conversations, seed local data, and call `/api/assistant/entry`.
2. Add deterministic provider/tool-call fixtures if the current mock provider cannot exercise tool selection.
3. Seed captures/messages/tasks/calendar-surface data needed for the proof without touching operator real data.
4. Add assertions for message persistence, assistant text, tool-grounded content, safe-mode denial, and provenance/recall context.
5. Add a short evidence section to this ticket after implementation with the exact commands and fixture limits.

# Acceptance Criteria

1. The smoke proof fails if `/api/assistant/entry` stops producing an assistant reply for a normal thread question.
2. The smoke proof fails if the assistant cannot use Now/task/calendar/recall context through the chat tool surface.
3. The smoke proof fails if a blocked writeback request is reported as completed.
4. The smoke proof validates persisted thread continuity across at least two user turns.
5. The proof is runnable on a developer machine without real third-party credentials.

# Verification

- `cargo test -p veld conversation_agent_smoke --test conversation_agent_smoke -- --test-threads=1`
- `cargo test -p veld chat --lib -- --test-threads=1`
- `npm --prefix clients/web test -- src/views/threads/ThreadView.test.tsx src/core/MessageComposer/MessageComposer.test.tsx`
- `cargo fmt --all --check`
- `git diff --check`

# Evidence Notes

Implemented a deterministic backend smoke test in `crates/veld/tests/conversation_agent_smoke.rs`.

The fixture uses in-memory SQLite storage plus a scripted `vel_llm::LlmProvider`; it does not require OpenAI, Todoist, Google Calendar, or live network credentials. Seed data is disposable and local to the test:

- one open Todoist-backed commitment surfaced through Now/tasks
- one current calendar signal surfaced through Now schedule tools
- one semantic note record for recall/provenance assertions
- default SAFE MODE/writeback-disabled config for blocked Todoist create/complete assertions

The smoke test calls `/api/assistant/entry` across one persisted conversation and covers:

- "What should I do now?"
- "What do you remember about `<seeded topic>`?"
- "Show my open tasks."
- "What is on my calendar?"
- "Create a Todoist task ..." blocked by SAFE MODE
- "Complete task `<id>`" blocked by SAFE MODE for an eligible Todoist-backed task fixture

Verification run on 2026-05-05:

- `cargo test -p veld conversation_agent_smoke --test conversation_agent_smoke -- --test-threads=1` - passed, 1 test
- `cargo test -p veld chat --lib -- --test-threads=1` - passed, 43 tests
- `npm --prefix clients/web test -- src/views/threads/ThreadView.test.tsx src/core/MessageComposer/MessageComposer.test.tsx` - passed, 44 tests across 2 files
- `cargo fmt --all --check` - passed
- `git diff --check` - passed
