# Vel — top-level build and dev
# veld binds 127.0.0.1:4130 by default; web dev proxy targets the same origin unless overridden.

.PHONY: build build-api build-web clean dev dev-api dev-web dev-openai-oauth download-chat-model check-llm-setup check-apple-swift apple-open apple-setup-simulator apple-build-ios-sim apple-build-watch-sim apple-run-ios-sim apple-run-watch-sim apple-run-all-sim apple-build apple-run apple-build-ios-device apple-install-ios-device apple-build-watch-device apple-install-watch-device apple-install-devices apple-list-devices apple-test install-web lint-web seed smoke test test-api test-web test-cli coverage-cli coverage-cli-collect coverage-cli-report coverage-cli-check verify verify-repo-truth ci fmt-check clippy-check bootstrap-demo-data container-build container-up container-down container-config docker-build docker-up docker-down podman-build podman-up podman-down nix-shell-info nix-dev-api nix-build

build: build-api build-web

build-api:
	cargo build -p veld

build-web: install-web
	cd clients/web && npm run build

# Run API only (migrations run on startup) with Rust source watching. Use in one terminal.
dev-api:
	@node scripts/dev-api-watch.mjs

# Run the localhost OpenAI OAuth proxy expected by the checked-in oauth-openai profile.
dev-openai-oauth:
	@bash scripts/openai-oauth.sh run --base-url http://127.0.0.1:8014/v1

# Run web dev server only. Set VELD_URL to point the Vite proxy at a non-default veld origin.
# Set VITE_API_URL only when you intentionally want the browser to call an explicit API base directly.
dev-web:
	cd clients/web && npm run dev

# Run both: veld in background, then web dev server. Ctrl+C stops both. Requires bash.
dev:
	@bash scripts/dev.sh

# Install frontend dependencies.
install-web:
	cd clients/web && npm ci

# Frontend lint.
lint-web: install-web
	cd clients/web && npm run lint

# Lint and verification.
fmt-check:
	cargo fmt --all -- --check

clippy-check:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

verify-repo-truth:
	node scripts/verify-repo-truth.mjs

coverage-cli-collect:
	node --test scripts/run-cli-coverage.test.mjs
	node scripts/run-cli-coverage.mjs

coverage-cli-report:
	node scripts/check-cli-line-coverage.mjs
	node scripts/check-cli-coverage.mjs

coverage-cli-check: coverage-cli-collect
	node scripts/check-cli-line-coverage.mjs --check
	node scripts/check-cli-coverage.mjs --check

test-cli:
	cargo test -p vel-cli

coverage-cli: coverage-cli-collect coverage-cli-report
	@true

verify: verify-repo-truth coverage-cli-check fmt-check clippy-check lint-web test
	@true

# Download default chat model (Qwen2.5-1.5B-Instruct, ~1.1 GB) to configs/models/weights/. After this, make dev uses it when llama-server is on PATH.
download-chat-model:
	@bash scripts/download-chat-model.sh

check-llm-setup:
	@bash scripts/check-llm-setup.sh

check-apple-swift:
	@bash scripts/check-apple-swift.sh

apple-open:
	@bash scripts/apple-open.sh

apple-setup-simulator:
	@bash scripts/apple-setup-simulator.sh

apple-build-ios-sim:
	@bash scripts/apple-build-ios-sim.sh

apple-build-watch-sim:
	@bash scripts/apple-build-watch-sim.sh

apple-run-ios-sim:
	@bash scripts/apple-run-ios-sim.sh

apple-run-watch-sim:
	@bash scripts/apple-run-watch-sim.sh

apple-run-all-sim: apple-run-ios-sim apple-run-watch-sim

apple-build: apple-build-ios-sim

apple-run: apple-run-ios-sim

apple-build-ios-device:
	@bash scripts/apple-build-ios-device.sh

apple-install-ios-device:
	@bash scripts/apple-install-ios-device.sh

apple-build-watch-device:
	@bash scripts/apple-build-watch-device.sh

apple-install-watch-device:
	@bash scripts/apple-install-watch-device.sh

apple-install-devices:
	@bash scripts/apple-install-devices.sh

apple-list-devices:
	@bash scripts/apple-list-devices.sh

apple-test: check-apple-swift

# Seed sample chat data. Requires veld running (default http://localhost:4130).
seed:
	cd clients/web && npm run seed

test: test-api test-web

test-api:
	cargo test --workspace --all-features

test-web: install-web
	cd clients/web && npm run test

# Full repo check target for local CI parity.
ci: verify build-web

# Smoke test for daemon/API/CLI.
smoke:
	./scripts/ci-smoke.sh

bootstrap-demo-data:
	./scripts/bootstrap-demo-data.sh

container-build:
	./scripts/container-build.sh veld:latest

container-up:
	./scripts/container-compose.sh up -d --build

container-down:
	./scripts/container-compose.sh down

container-config:
	./scripts/container-compose.sh config

docker-build: container-build

docker-up: container-up

docker-down: container-down

podman-build:
	CONTAINER_RUNTIME=podman ./scripts/container-build.sh veld:latest

podman-up:
	CONTAINER_RUNTIME=podman ./scripts/container-compose.sh up -d --build

podman-down:
	CONTAINER_RUNTIME=podman ./scripts/container-compose.sh down

nix-shell-info:
	nix-shell --run 'rustc --version && cargo --version && node --version && npm --version'

nix-dev-api:
	nix-shell --run 'cargo run -p veld'

nix-build:
	nix-shell --run 'make build'

clean:
	cargo clean
	rm -rf clients/web/node_modules clients/web/dist
