---
title: LLM Env Token Autodetection
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-04-29
updated: 2026-04-29
depends_on:
  - 033-llm-provider-interface
labels:
  - llm
  - web
  - secrets
  - phase-5
---

# Context & Objectives

Direct OpenAI API profiles should be usable from daemon-held environment tokens without requiring operators to paste API keys into the web UI. The web System surface should report that a server-side token is available while never exposing the token value.

# Impacted Files & Symbols

- **Crate**: `crates/veld`
  - **Symbols**: `llm::provider_from_profile`, `llm::handshake_profile`, `services::llm_settings`
- **Client**: `clients/web`
  - **Symbols**: `LlmSettingsData`, `LlmProfileSettingsData`, `llmRoutingProfiles`, System LLM routing controls
- **Docs**:
  - `configs/models/README.md`
  - `docs/user/setup.md`

# Technical Requirements

1. Resolve direct OpenAI API tokens from daemon settings first, then environment fallback.
2. Support profile-specific environment variables before generic OpenAI variables.
3. Keep API responses limited to token presence/source metadata, never token values.
4. Allow web handshakes and routing controls to use server-detected env tokens without client-side secret entry.
5. Keep `openai_oauth` localhost safety unchanged.
6. Synthesize an `openai-api-env` profile when a direct OpenAI token exists but no checked-in profile is present, without silently making host credentials the chat default.
7. Ensure local dev launchers load ignored env files before spawning `veld`, so env-token detection works when the token is repo-local instead of exported by the parent shell.

# Supported Env Vars

Lookup order for `openai_api` profile `my-profile`:

1. `VEL_LLM_OPENAI_API_KEY_MY_PROFILE`
2. `VEL_OPENAI_API_KEY`
3. `OPENAI_API_KEY`

# Acceptance Criteria

1. [x] `veld` can register an `openai_api` model profile from an env token when no stored key exists.
2. [x] `POST /api/llm/handshake` can use a server env token when no draft API key is submitted.
3. [x] `GET /api/settings` reports `has_api_key` and `api_key_source` without exposing the token.
4. [x] Web LLM routing maps env-token metadata and enables OpenAI API handshakes when an env token is detected.
5. [x] User docs name the supported env vars and preserve the daemon-owned secret boundary.
6. [x] Env-token-only hosts get a synthetic `openai-api-env` profile so `veld` and web can present the token-backed profile without hand-written TOML.
7. [x] `make dev` and `make dev-api` source local env files before `veld` starts, without logging token values.

# Verification

- `cargo test -p veld llm_settings --lib -- --test-threads=1`
- `cargo test -p veld llm::tests --lib -- --test-threads=1`
- `npm --prefix clients/web test -- src/views/system/SystemProvidersSection.test.ts src/types.test.ts`
- `git diff --check`
