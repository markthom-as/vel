---
title: OpenAI Chat Completions Token Budget Parameter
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
  - openai
  - phase-5
---

# Context & Objectives

The direct `openai_api` provider failed against newer OpenAI chat models because it sent the legacy `max_tokens` request field. The backend rejects that field and requires `max_completion_tokens`.

# Impacted Files & Symbols

- **Crate**: `crates/vel-llm`
  - **Symbols**: `providers::openai_api::OpenAIRequest`, `OpenAiApiProvider::generate`

# Technical Requirements

1. Keep local OpenAI-compatible providers such as llama.cpp on their existing request shape.
2. Send `max_completion_tokens` for direct OpenAI API chat-completions requests.
3. Do not send the legacy `max_tokens` field from the direct OpenAI provider.
4. Add a focused regression test that inspects the outbound direct OpenAI request body.

# Acceptance Criteria

1. [x] Direct `openai_api` generation uses `max_completion_tokens`.
2. [x] Direct `openai_api` generation omits `max_tokens`.
3. [x] Existing `veld` LLM routing tests still pass.

# Verification

- `cargo test -p vel-llm openai_api --lib -- --test-threads=1`
- `cargo test -p vel-llm --lib`
- `cargo test -p veld llm::tests --lib -- --test-threads=1`
- `cargo check -p veld --all-targets`
- `cargo fmt --all --check`
- `git diff --check`
