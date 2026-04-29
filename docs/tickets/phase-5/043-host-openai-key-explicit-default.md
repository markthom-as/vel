---
title: Host OpenAI Key Explicit Default
status: complete
owner: staff-eng
type: bugfix
priority: high
created: 2026-04-29
updated: 2026-04-29
depends_on:
  - 041-llm-env-token-autodetect
labels:
  - llm
  - web
  - secrets
  - phase-5
---

# Context & Objectives

Host environment OpenAI keys are useful for local setup, but Vel should not silently route model work through a host key just because the daemon detects one. Detection should stay visible, and the operator should be nudged to opt in explicitly.

# Impacted Files & Symbols

- **Crate**: `crates/veld`
  - **Symbols**: `services::llm_settings`, `llm::build_chat_router_from_models_dir`
- **Client**: `clients/web`
  - **Symbols**: `NudgeZone`, `NudgeActions`, `useNudgeZoneData`, `nowNudgePresentation`
- **Docs**:
  - `docs/tickets/phase-5/041-llm-env-token-autodetect.md`
  - `docs/user/setup.md`
  - `configs/models/README.md`

# Technical Requirements

1. Do not use the synthetic `openai-api-env` profile as the chat default merely because an env token exists.
2. Continue to expose env-token profile metadata so the operator can inspect or explicitly select it.
3. Allow an explicit settings update to set `openai-api-env` as the default when the env token exists.
4. Show an operator nudge when a host OpenAI key is detected but not selected as the default.
5. Provide nudge actions to set the profile as default or open the LLM provider settings.

# Acceptance Criteria

1. [x] `GET /api/settings` reports `openai-api-env` but leaves `default_chat_profile_id` null when routing has no chat profile.
2. [x] The chat router does not auto-select `openai-api-env` when routing has no chat profile.
3. [x] A settings patch can explicitly select `openai-api-env` as the default.
4. [x] Web NudgeZone shows a host-key nudge with `Use default` and `Open` actions when applicable.

# Verification

- `cargo test -p veld llm_settings --lib -- --test-threads=1`
- `cargo test -p veld llm::tests --lib -- --test-threads=1`
- `npm --prefix clients/web test -- src/shell/NudgeZone/NudgeZone.test.tsx src/views/system/SystemProvidersSection.test.ts src/types.test.ts`
- `cd clients/web && npx eslint --max-warnings=0 src/shell/NudgeZone/NudgeZone.tsx src/shell/NudgeZone/NudgeActions.tsx src/shell/NudgeZone/useNudgeZoneData.ts src/shell/NudgeZone/NudgeZone.test.tsx`
- `cargo check -p veld --all-targets`
- `cargo fmt --all --check`
- `git diff --check`

Note: scoped ESLint on `src/views/now/nowNudgePresentation.tsx` still hits the repository's existing `react-refresh/only-export-components` file-level rule because that module already exports shared helpers alongside components.
