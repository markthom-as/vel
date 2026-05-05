---
title: Chat First-Run Health And Repair
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-05-05
depends_on:
  - 033-llm-provider-interface
  - 041-llm-env-token-autodetect
  - 043-host-openai-key-explicit-default
  - 044-openai-oauth-chat-completions-token-budget
labels:
  - chat
  - llm
  - web
  - setup
  - phase-5
---

# Context & Objectives

Vel already has a persisted conversation path, `/api/assistant/entry`, model-profile routing, host OpenAI key detection, and web provider controls. The remaining first-run gap is usability: when chat cannot answer, the operator needs a precise readiness state and a repair action instead of a generic "Chat model not configured" failure.

This ticket makes the default conversational-agent setup path boring and inspectable without weakening the existing daemon-held secret boundary or silently opting into host credentials.

# Impacted Files & Symbols

- **Crate**: `crates/veld`
  - **Symbols**: `services::llm_settings`, `llm::build_chat_router_from_models_dir`, `services::chat::messages::chat_model_not_configured_error`, settings and handshake routes
- **Crate**: `crates/vel-api-types`
  - **Symbols**: settings or chat-readiness DTOs, if a new transport shape is required
- **Client**: `clients/web`
  - **Symbols**: `SystemProvidersSection`, `MessageComposer`, `ThreadView`, `NudgeZone`, LLM routing types/decoders
- **Docs**:
  - `configs/models/README.md`
  - `docs/user/setup.md`
  - `README.md`

# Technical Requirements

1. Surface a single chat readiness summary that answers:
   - whether a default chat profile is selected
   - whether a fallback profile is selected
   - whether the selected provider can handshake
   - whether a host OpenAI token is detected but not selected
   - whether the localhost OpenAI OAuth proxy appears unavailable
   - whether a local OpenAI-compatible provider is missing or unreachable
2. Keep token values and raw secrets out of settings, readiness payloads, logs, prompts, and test snapshots.
3. Preserve explicit opt-in for the synthetic `openai-api-env` profile; detection must not make it the default automatically.
4. Provide stable, operator-readable repair actions such as:
   - open model settings
   - select detected env-backed OpenAI profile
   - start or repair the localhost OpenAI OAuth proxy
   - run the LLM setup check
5. Make the web composer and Threads surface show readiness/repair state before or alongside failed sends.
6. Keep route handlers thin: readiness assembly should live in a service, with route code limited to auth/request/DTO mapping.
7. Update setup docs so a first-time operator can get from a clean checkout to one successful assistant reply without reading implementation tickets.

# Non-Goals

- No new model provider.
- No automatic remote-provider selection from host credentials.
- No raw API key entry in chat prompts or client-side persistence.
- No token streaming, turn cancellation, or tool trace UI; those belong to `047-assistant-turn-status-retry-and-cancel.md`.
- No broad redesign of System settings.

# Implementation Steps

1. Audit the current LLM settings, handshake, and chat failure paths to choose whether readiness belongs in the existing settings payload or a narrow new route.
2. Add a typed readiness model with machine-readable status codes and short operator-facing repair labels.
3. Wire readiness into the web System providers section and the message composer failure/disabled state.
4. Add tests for no profile, env profile detected but unselected, selected env profile, OAuth proxy unavailable, and local provider unavailable.
5. Update setup docs and the model config README with the shortest working OpenAI API and OAuth paths.

# Acceptance Criteria

1. A clean checkout with no model profile returns a chat readiness payload that names the missing default profile and at least one repair action.
2. A host OpenAI key produces a visible env-backed profile/readiness state without exposing the token and without auto-selecting it.
3. Selecting the env-backed profile makes readiness pass when the provider handshake succeeds.
4. A failed assistant send in the web composer shows the same actionable readiness state instead of only a generic backend error.
5. Existing LLM routing tests for secret redaction and explicit host-key opt-in still pass.

# Verification

- `cargo test -p veld llm_settings --lib -- --test-threads=1`
- `cargo test -p veld llm::tests --lib -- --test-threads=1`
- `cargo test -p veld chat --lib -- --test-threads=1`
- `npm --prefix clients/web test -- src/views/system/SystemProvidersSection.test.ts src/core/MessageComposer/MessageComposer.test.tsx src/types.test.ts`
- `cargo fmt --all --check`
- `git diff --check`

# Evidence Notes

Implemented chat readiness in the daemon-owned LLM/settings boundary and surfaced it through System provider settings, the explicit `/api/llm/chat-readiness` route, and assistant-entry error responses.

Verification run on 2026-05-05:

- `cargo test -p veld chat_readiness --lib -- --test-threads=1` - passed
- `cargo test -p veld llm_settings --lib -- --test-threads=1` - passed
- `cargo test -p veld llm::tests --lib -- --test-threads=1` - passed
- `cargo test -p veld chat --lib -- --test-threads=1` - passed
- `cargo check -p vel-api-types` - passed
- `cargo fmt --all --check` - passed
- `git diff --check` - passed
- `npm --prefix clients/web test -- src/views/system/SystemProvidersSection.test.ts src/core/MessageComposer/MessageComposer.test.tsx src/types.test.ts --run` - passed
