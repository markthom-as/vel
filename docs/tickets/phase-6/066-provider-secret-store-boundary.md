---
title: Provider Secret Store Boundary
status: planned
surface: backend, storage, integrations
---

# Provider Secret Store Boundary

## Context

Provider credentials for Todoist, Google Calendar, and direct OpenAI API profiles are currently serialized through generic settings storage. Public integration settings are separated from secret-shaped values at the service layer, but the durable storage path is still an ordinary JSON settings row that broad settings readers can access.

Vel's repository rules require credential indirection and narrow point-of-use access. This ticket closes the immediate backend smell without introducing a remote secret manager or mandatory cloud dependency.

## Scope

- Introduce a local storage boundary for secret settings that is distinct from generic operator settings at the repository API level.
- Move Todoist, Google Calendar, and OpenAI API profile secret reads/writes to that boundary.
- Keep existing on-disk compatibility for current local databases unless a migration is explicitly required.
- Keep secret values out of public integration DTOs, logs, traces, and config templates.
- Add focused tests proving generic settings listing no longer returns known provider secret records.

## Non-Goals

- Implement macOS Keychain, platform keystore, or encrypted-at-rest storage in this slice.
- Change OAuth or provider token exchange behavior.
- Change web UI fields beyond what is required to preserve existing public status responses.

## Verification

- `cargo test -p vel-storage secret`
- `cargo test -p veld integrations_do_not_expose_provider_secrets`
- `cargo fmt --all --check`
