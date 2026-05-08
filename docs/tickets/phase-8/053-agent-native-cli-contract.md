---
title: Agent Native CLI Contract
status: complete
owner: staff-eng
type: implementation
priority: high
created: 2026-05-08
depends_on:
  - 031-tool-runner-abstraction
  - 037-security-observability-hardening
labels:
  - vel-cli
  - agents
  - phase-8
---

# Context & Objectives

Trevin Chow's May 2026 "10 Principles for Agent-Native CLIs" reframes CLI quality around agent execution rather than human-only terminal ergonomics. The linked Cloudflare and HeyGen CLI/skills examples add three concrete requirements that Vel should absorb into `vel-cli`:

- machine-readable CLI introspection, not just `--help`
- mechanically enforced command vocabulary and flag conventions
- a feedback lane for agents to report friction instead of silently retrying

Vel already has some table-stakes behavior: many data-returning commands support `--json`, list commands use bounded defaults, mutation paths are mediated by backend policy, and run/connect commands expose durable lifecycle state. This ticket covers the first agent-native CLI implementation slice rather than pretending the whole ten-principle checklist is closed.

# Ownership

- `crates/vel-cli`: owns CLI command parsing, machine-readable agent context, local feedback recording, and static vocabulary checks.
- `docs/user/coding-workflows.md`: owns operator-facing guidance for agent CLI usage when behavior becomes durable enough to document.
- Future SDK/MCP work: may consume `vel agent-context`, but must not make `vel-cli` depend on an MCP server.

# Technical Requirements

- [x] Add `vel agent-context` as versioned, structured JSON describing:
  - schema version
  - command tree generated from the live Clap command graph
  - global flags
  - known agent-native conventions and current coverage notes
  - cited source findings for the design contract
- [x] Add `vel feedback <text>`:
  - writes one JSONL record under `var/feedback/cli-feedback.jsonl`
  - records timestamp, source, message, cwd, and optional command context
  - optionally POSTs the same record to `--endpoint` or `VEL_CLI_FEEDBACK_ENDPOINT`
  - supports `--json`
- [x] Add a static CLI vocabulary test that rejects obvious anti-agent command/flag drift:
  - command/subcommand names `info` and `ls`
  - confirmation bypass flags like `--skip-confirmations`
  - alternate JSON-output flags like `--format-json`, `--output-json`, or `--output`
- [ ] Broaden uniform `--json` coverage for every data-returning command.
- [ ] Add durable async job ledger and `--wait` coverage for future long-running submission commands that do not already map onto run/connect lifecycle state.
- [ ] Add profile command family if Vel grows cross-session CLI identity beyond current config/env precedence.
- [ ] Add a generic artifact delivery contract once commands produce file or webhook-deliverable artifacts outside existing backup/export paths.

# Non-Goals

- No new backend route.
- No remote telemetry by default.
- No MCP server implementation in this slice.
- No broad command renaming that would break existing operator scripts.

# Acceptance Criteria

1. `vel agent-context` works without daemon access and emits parseable JSON.
2. The command tree in `agent-context` is generated from the live parser rather than a hand-maintained list.
3. `vel feedback` writes locally by default and does not require a network endpoint.
4. Optional feedback POST failures are surfaced as command failures after the local record is written.
5. Tests cover the new command parsing, JSON shape, local feedback write, and vocabulary guardrail.

# Verification

- `cargo test -p vel-cli agent_context` - passed 2026-05-08
- `cargo test -p vel-cli feedback` - passed 2026-05-08
- `cargo test -p vel-cli cli_vocabulary` - passed 2026-05-08
- `cargo test -p vel-cli --test cli_binary agent_context_command_prints_machine_readable_context` - passed 2026-05-08
- `cargo test -p vel-cli --test cli_binary feedback_command_writes_local_jsonl` - passed 2026-05-08
