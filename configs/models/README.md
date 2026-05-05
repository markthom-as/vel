# Model profiles and routing

- **Profile tomls** — One file per model/backend (e.g. `local-qwen3-coder.toml`, `local-qwen25-fast.toml`). Required: `id`, `provider`, `base_url`, `model`. Optional: `context_window`, `max_output_tokens`, `temperature`, `supports_tools`, `supports_json`, `enabled`.
- **routing.toml** — `[default]` section: task class → profile id (e.g. `chat = "local-qwen3-coder"`, `summarize = "local-qwen25-fast"`, `judge = "local-qwen25-fast"`).
- **Template files** — `templates/profile.template.toml` and `templates/routing.template.toml` provide canonical starter shapes.
- **Schema files** — `config/schemas/model-profile.schema.json` and `config/schemas/model-routing.schema.json` define machine-readable contracts.

Load via `vel_config::load_model_profiles("configs/models")` and `vel_config::load_routing("configs/models/routing.toml")`. Invalid or duplicate configs fail on startup. See `crates/vel-config/src/models.rs` and docs/llm-backend-plan/.

## Optional remote provider profile (`openai_oauth`)

You can add an `openai_oauth` profile (example: `oauth-openai`) for optional overflow via a local OpenAI-compatible proxy. It is registered whenever the profile is enabled and the `base_url` points to `localhost`/`127.0.0.1`.

The checked-in routing prefers `oauth-openai` for `chat` when that profile exists, then falls back to `local-qwen3-coder` if the OAuth profile is absent or fails.

The checked-in `oauth-openai` profile expects a localhost proxy at `http://127.0.0.1:8014/v1`. Vel starts that proxy through [scripts/openai-oauth.sh](/home/jove/code/vel/scripts/openai-oauth.sh) during `make dev`, and you can launch it manually with `make dev-openai-oauth`.

## Direct OpenAI API profile tokens

Direct `openai_api` profiles keep API tokens out of checked-in TOML. `veld` resolves them from daemon-owned saved settings first, then from environment variables in this order:

1. `VEL_LLM_OPENAI_API_KEY_<PROFILE_ID>` with the profile id uppercased and non-alphanumeric characters replaced by `_`
2. `VEL_OPENAI_API_KEY`
3. `OPENAI_API_KEY`

For example, profile `openai-api-1` can use `VEL_LLM_OPENAI_API_KEY_OPENAI_API_1`. If an env token is present but no `openai_api` TOML profile exists, `veld` exposes a synthetic `openai-api-env` profile without silently making it the chat default. The operator can explicitly set it as default from the host-key nudge or LLM provider settings. The synthetic profile defaults to `https://api.openai.com/v1` and `gpt-5.4`; override the model with `VEL_LLM_OPENAI_MODEL`, `VEL_OPENAI_MODEL`, or `OPENAI_MODEL`, and override the base URL with `VEL_OPENAI_BASE_URL` or `OPENAI_BASE_URL`.

The web Settings surface only receives token presence/source metadata such as `Saved`, `Env`, or `Missing`; it never receives the token value.

`make dev` and `make dev-api` load ignored local env files before starting `veld`: `../.env`, `.env`, `.env.local`, `.env.development`, then `.env.development.local`. Already-exported shell variables take precedence over file values.

## Chat readiness and first-run repair

Use `GET /api/llm/chat-readiness` to inspect the single daemon-owned chat setup state before sending an assistant message. The readiness payload reports whether a default or fallback chat profile is selected, whether the selected provider can complete a metadata handshake, whether a host OpenAI token is detected but unselected, and whether the localhost OAuth proxy or local OpenAI-compatible provider appears unavailable.

The payload intentionally returns only status codes, profile ids, provider names, and repair labels. It does not include saved API keys, env-token values, bearer headers, prompt-visible credentials, or raw secret material.

Stable repair actions currently include:

- `open_model_settings` — open model settings and select or repair a chat profile.
- `select_openai_api_env` — explicitly select the detected `openai-api-env` profile.
- `start_openai_oauth_proxy` — start or repair the localhost OpenAI OAuth proxy.
- `run_llm_setup_check` — run `make check-llm-setup` from the repo root.

## Local dev (make dev)

Chat assistant replies use the profile in `routing.toml` under `chat` (e.g. `local-qwen3-coder`, port 8012). The fast utility profile uses `local-qwen25-fast` on port 8013. To run the LLM backend as part of `make dev`:

1. **Download the default chat model (once):**
   ```bash
   ./scripts/download-chat-model.sh
   ```
   This fetches Qwen2.5-1.5B-Instruct (q4_k_m, ~1.1 GB) into `configs/models/weights/`. `make dev` will use it automatically as the primary fallback if **VEL_LLM_MODEL** is not set.

2. Install [llama.cpp](https://github.com/ggerganov/llama.cpp) and ensure `llama-server` is on your PATH.

3. For the intended two-tier setup, put the model paths in `vel.toml`:
   - `llm_model_path = "/path/to/qwen3-coder-30b-a3b-instruct-*.gguf"`
   - `llm_fast_model_path = "/path/to/qwen2.5-coder-14b-instruct-*.gguf"`

   Environment variables still override file config:
   - `VEL_LLM_MODEL`
   - `VEL_LLM_FAST_MODEL`

4. If chat routing uses `oauth-openai`, make sure a Codex auth file exists. If needed, run:
   ```bash
   npx @openai/codex login
   ```

   If chat routing uses a direct `openai_api` profile, set one of the supported env token variables before starting `veld`.

5. Run `make dev`. The script starts the primary server when `VEL_LLM_MODEL` is available, the fast server when `VEL_LLM_FAST_MODEL` is set, and the localhost OpenAI OAuth proxy when the active chat or fallback profile requires it, then starts veld and the web app. Ctrl+C stops all.

To run the servers manually, use `scripts/llm-server.sh` for the primary model, `scripts/llm-server-fast.sh` for the fast model, and `scripts/openai-oauth.sh run --base-url http://127.0.0.1:8014/v1` for the checked-in OAuth proxy.

Before starting, use `make check-llm-setup` to confirm model paths, `llama-server`, GPU visibility, and localhost OpenAI OAuth readiness from the current shell.
