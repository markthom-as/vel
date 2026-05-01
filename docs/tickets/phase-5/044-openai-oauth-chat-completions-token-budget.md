---
title: OpenAI OAuth Chat Completions Token Budget Parameter
status: complete
owner: staff-eng
type: bugfix
priority: high
created: 2026-05-01
updated: 2026-05-01
depends_on:
  - 042-openai-chat-completions-token-budget
labels:
  - llm
  - openai
  - phase-5
---

# Context & Objectives

The `openai_oauth` provider still reused the local llama.cpp request adapter after the direct
`openai_api` provider moved to `max_completion_tokens`. That left web/`veld` chat requests
through the local OpenAI OAuth proxy sending the legacy `max_tokens` field, which newer OpenAI
chat models reject.

# Impacted Files & Symbols

- **Crate**: `crates/vel-llm`
  - **Symbols**: `providers::llama_cpp::LlamaCppConfig`, `providers::openai_oauth::OpenAiOauthProvider`
- **Crate**: `crates/veld`
  - **Symbols**: `llm::provider_from_profile`, `llm::handshake_profile`

# Technical Requirements

1. Keep llama.cpp profiles on the legacy `max_tokens` chat-completions request field.
2. Send `max_completion_tokens` for `openai_oauth` chat-completions requests.
3. Do not send `max_tokens` from the `openai_oauth` provider.
4. Add focused regression coverage for both provider request shapes.

# Acceptance Criteria

1. [x] `openai_oauth` generation uses `max_completion_tokens`.
2. [x] `openai_oauth` generation omits `max_tokens`.
3. [x] Local llama.cpp generation still uses `max_tokens`.
4. [x] `vel-llm` provider tests pass.

# Verification

- `cargo test -p vel-llm openai_oauth --lib -- --test-threads=1`
- `cargo test -p vel-llm llama_cpp --lib -- --test-threads=1`
