# Vel Ticket Queue

This file is the index for execution tickets under `docs/tickets/`.

Use it to find the right active or planned work item after you read [MASTER_PLAN.md](../MASTER_PLAN.md).

## Authority

- [MASTER_PLAN.md](../MASTER_PLAN.md) is the source of truth for shipped behavior, phase status, and queue shape.
- This file is the queue navigation aid for contributors and coding agents.
- Individual tickets define the intended implementation target for a bounded change.

## How To Use The Queue

1. Start with [MASTER_PLAN.md](../MASTER_PLAN.md).
2. Check [architecture-first-parallel-queue.md](architecture-first-parallel-queue.md) if the work touches docs, contracts, schemas, manifests, integrations, or self-awareness.
3. Pick the phase closest to the boundary you are changing.
4. Open the specific ticket before editing code or docs.
5. If you add a new ticket or change queue shape, update both this file and the Master Plan.

## Architecture-First Queue

Use [architecture-first-parallel-queue.md](architecture-first-parallel-queue.md) when the work spans architecture docs, schemas, contracts, manifests, or queue sequencing. That queue is the canonical “do these first” lane before broader implementation breadth.

For active lane ownership and non-overlapping write scopes, use the phase execution boards:
- [phase-2/parallel-execution-board.md](phase-2/parallel-execution-board.md)
- [phase-3/parallel-execution-board.md](phase-3/parallel-execution-board.md)
- [phase-4/parallel-execution-board.md](phase-4/parallel-execution-board.md)

## Phase 1: Structural Foundations

Execution evidence: [phase-1/phase-1-evidence-matrix.md](phase-1/phase-1-evidence-matrix.md)

- [001-storage-modularization.md](phase-1/001-storage-modularization.md) `[complete]` Storage repository pattern and transaction lifecycles
- [002-typed-context-transition.md](phase-1/002-typed-context-transition.md) `[complete]` Pure-core and typed-context transition
- [003-service-dto-layering.md](phase-1/003-service-dto-layering.md) `[complete]` Service/DTO boundary and standardized error handling
- [011-documentation-truth-repair.md](phase-1/011-documentation-truth-repair.md) `[complete]` Documentation truth repair and architecture mapping
- [015-http-surface-auth-hardening.md](phase-1/015-http-surface-auth-hardening.md) `[complete]` Auth-by-default HTTP surfaces and deny-by-default routing
- [018-cross-cutting-system-traits-baseline.md](phase-1/018-cross-cutting-system-traits-baseline.md) `[complete]` Cross-cutting trait baseline and subsystem audit
- [020-documentation-catalog-single-source.md](phase-1/020-documentation-catalog-single-source.md) `[complete]` Single-source documentation catalog and surfaced-doc parity
- [021-canonical-schema-and-config-contracts.md](phase-1/021-canonical-schema-and-config-contracts.md) `[complete]` Canonical schema catalog, object definitions, and config templates
- [022-data-sources-and-connector-architecture.md](phase-1/022-data-sources-and-connector-architecture.md) `[complete]` Canonical data sources, integration families, and connector contracts
- [023-self-awareness-and-supervised-self-modification.md](phase-1/023-self-awareness-and-supervised-self-modification.md) `[complete]` Vel self-awareness, repo visibility, and supervised self-modification
- [024-machine-readable-schema-and-manifest-publication.md](phase-1/024-machine-readable-schema-and-manifest-publication.md) `[complete]` Publish machine-readable schema and manifest resources for shared contract surfaces
- [025-config-and-contract-fixture-parity.md](phase-1/025-config-and-contract-fixture-parity.md) `[complete]` Ensure template and fixture parity for config and contract artifacts used by tests and docs

## Phase 2: Distributed State, Offline Clients & System-Of-Systems

Historical lane. Some unfinished original-scope work from this phase was re-scoped into active Phases 5, 6, and 8.

- [004-signal-reducer-pipeline.md](phase-2/004-signal-reducer-pipeline.md) `[baseline shipped]` Pluggable signal ingestion and context reducer pipeline
- [005-hlc-sync-implementation.md](phase-2/005-hlc-sync-implementation.md) `[re-scoped to Phase 6]` Sync ordering primitive and deterministic conflict resolution baseline
- [006-connect-launch-protocol.md](phase-2/006-connect-launch-protocol.md) `[re-scoped to Phase 8]` Agent connect launch protocol and supervision
- [012-tester-readiness-onboarding.md](phase-2/012-tester-readiness-onboarding.md) `[re-scoped to Phase 5]` Tester-readiness onboarding and node discovery closure
- [016-capability-broker-secret-mediation.md](phase-2/016-capability-broker-secret-mediation.md) `[baseline shipped]` Capability broker and secret mediation
- [019-operator-accessibility-config-clarity.md](phase-2/019-operator-accessibility-config-clarity.md) `[baseline shipped]` Operator-surface accessibility and effective-config clarity closure

## Phase 3: Deterministic Verification & Continuous Alignment

- [007-day-simulation-harness.md](phase-3/007-day-simulation-harness.md) `[complete]` Deterministic replay engine and day simulation harness
- [008-llm-eval-pipeline.md](phase-3/008-llm-eval-pipeline.md) `[complete]` LLM-as-a-judge evaluation pipeline
- [013-user-documentation-architecture.md](phase-3/013-user-documentation-architecture.md) `[complete]` Comprehensive user documentation and support wiki closure
- [017-execution-tracing-reviewability.md](phase-3/017-execution-tracing-reviewability.md) `[complete]` Execution tracing, handoff telemetry, and reviewability closure

## Phase 4: Autonomous Swarm, Graph RAG & Zero-Trust Execution

Historical lane. Some unfinished original-scope work from this phase was re-scoped into active Phases 6 and 8.

- [009-semantic-memory-rag.md](phase-4/009-semantic-memory-rag.md) `[re-scoped follow-on in Phase 6]` Semantic memory and graph RAG
- [010-wasm-agent-sandboxing.md](phase-4/010-wasm-agent-sandboxing.md) `[re-scoped follow-on in Phase 8]` Zero-trust WASM agent sandboxing
- [014-swarm-execution-sdk.md](phase-4/014-swarm-execution-sdk.md) `[re-scoped follow-on in Phase 8]` Swarm execution SDK and contract

## Phase 5: Local Harness & Operator Runtime MVP

Execution order and v0.1 release gate: [phase-5/README.md](phase-5/README.md)

- [026-core-run-event-schema.md](phase-5/026-core-run-event-schema.md) `[complete]` Canonical run and event schema for harness execution truth
- [027-sqlite-run-store.md](phase-5/027-sqlite-run-store.md) `[complete]` SQLite run store and migration baseline
- [028-artifact-store.md](phase-5/028-artifact-store.md) `[complete]` Filesystem artifact store with run linkage
- [029-policy-config-loader.md](phase-5/029-policy-config-loader.md) `[complete]` YAML/TOML policy loader with fail-closed validation
- [030-capability-resolution-engine.md](phase-5/030-capability-resolution-engine.md) `[complete]` Capability resolver with persisted policy decisions
- [031-tool-runner-abstraction.md](phase-5/031-tool-runner-abstraction.md) `[complete]` Structured tool runner abstraction with lifecycle events
- [032-mutation-protocol-discipline.md](phase-5/032-mutation-protocol-discipline.md) `[complete]` Mutation proposal/confirmation/commit discipline
- [033-llm-provider-interface.md](phase-5/033-llm-provider-interface.md) `[complete]` Provider-neutral LLM synthesis contract
- [034-vel-run-command.md](phase-5/034-vel-run-command.md) `[complete]` End-to-end `vel run` MVP command path
- [035-vel-dry-run-command.md](phase-5/035-vel-dry-run-command.md) `[complete]` `vel dry-run` policy and mutation preview mode
- [036-explainability-history-commands.md](phase-5/036-explainability-history-commands.md) `[complete]` `vel explain`, `vel runs`, and `vel artifacts` trust surfaces
- [037-security-observability-hardening.md](phase-5/037-security-observability-hardening.md) `[complete]` v0.1 hardening for redaction, write scope, and observability
- [038-standup-overdue-workflow-slice.md](phase-5/038-standup-overdue-workflow-slice.md) `[baseline shipped]` Morning standup overdue-task action workflow (`menu -> confirm -> apply -> undo`)
- [039-webui-ios-ipados-watch-plan.md](phase-5/039-webui-ios-ipados-watch-plan.md) `[baseline shipped]` Responsive iOS/iPadOS web surface and reduced watch edge-client scope
- [040-web-build-type-drift.md](phase-5/040-web-build-type-drift.md) `[complete]` Web TypeScript build drift repair
- [041-llm-env-token-autodetect.md](phase-5/041-llm-env-token-autodetect.md) `[complete]` Daemon-held env-token autodetection for direct OpenAI API model profiles
- [042-openai-chat-completions-token-budget.md](phase-5/042-openai-chat-completions-token-budget.md) `[complete]` Direct OpenAI API chat-completions token-budget compatibility
- [043-host-openai-key-explicit-default.md](phase-5/043-host-openai-key-explicit-default.md) `[complete]` Host OpenAI key detection remains explicit opt-in for chat defaults
- [044-openai-oauth-chat-completions-token-budget.md](phase-5/044-openai-oauth-chat-completions-token-budget.md) `[complete]` OpenAI OAuth chat-completions token-budget compatibility
- [045-chat-first-run-health-and-repair.md](phase-5/045-chat-first-run-health-and-repair.md) `[complete]` Chat readiness and first-run repair actions for model/provider setup
- [046-conversation-agent-smoke-proof.md](phase-5/046-conversation-agent-smoke-proof.md) `[complete]` Execution-backed smoke proof for daily-use conversational agent behavior
- [047-assistant-turn-status-retry-and-cancel.md](phase-5/047-assistant-turn-status-retry-and-cancel.md) `[complete]` Assistant turn lifecycle, retry, and cancel UX for Threads
- [048-assistant-capability-policy-surface.md](phase-5/048-assistant-capability-policy-surface.md) `[complete]` Visible assistant read/write capability and policy boundaries

## Native Apple Surface Cleanup

Ticket pack: [apple/README.md](apple/README.md)

- [001-ios-surface-architecture-and-shared-chrome.md](apple/001-ios-surface-architecture-and-shared-chrome.md) `[planned]` Decompose native SwiftUI surfaces and centralize repeated shell/status chrome
- [002-ios-now-surface-web-parity-and-scroll-polish.md](apple/002-ios-now-surface-web-parity-and-scroll-polish.md) `[planned]` Clean up Now hierarchy, clipping, scroll behavior, and web-parity presentation
- [003-ios-threads-composer-and-keyboard-ergonomics.md](apple/003-ios-threads-composer-and-keyboard-ergonomics.md) `[planned]` Rework Threads around list/detail/messages/composer and add keyboard dismissal
- [004-ios-system-pairing-and-settings-information-architecture.md](apple/004-ios-system-pairing-and-settings-information-architecture.md) `[planned]` Make System pairing/settings concise, grouped, and Apple-native
- [005-ios-real-device-visual-verification-matrix.md](apple/005-ios-real-device-visual-verification-matrix.md) `[planned]` Close the Apple UI cleanup with physical-device screenshots and visual checks

## Phase 6: Local Memory, Sync, And Recall Expansion

Ticket pack: [phase-6/README.md](phase-6/README.md)

- [040-sync-ordering-prerequisites.md](phase-6/040-sync-ordering-prerequisites.md) `[baseline shipped]` Node identity, ordering primitive, and conflict-proof prerequisites before sync reconciliation widens
- [041-semantic-memory-contract-lock.md](phase-6/041-semantic-memory-contract-lock.md) `[baseline shipped]` Semantic-memory contracts for embeddings, source objects, rebuilds, ranking, and diagnostics before migrations
- [042-todoist-ordering-conflict-proof.md](phase-6/042-todoist-ordering-conflict-proof.md) `[baseline shipped]` Todoist ordering conflict proof
- [043-ordering-conflict-operator-evidence.md](phase-6/043-ordering-conflict-operator-evidence.md) `[baseline shipped]` Operator evidence for ordering conflicts
- [044-semantic-recall-profile-diagnostics.md](phase-6/044-semantic-recall-profile-diagnostics.md) `[baseline shipped]` Semantic recall profile diagnostics
- [045-semantic-index-profile-health.md](phase-6/045-semantic-index-profile-health.md) `[baseline shipped]` Semantic index profile health checks
- [046-semantic-index-profile-diagnostics-api.md](phase-6/046-semantic-index-profile-diagnostics-api.md) `[baseline shipped]` Diagnostics API for semantic index profiles
- [047-semantic-processing-job-health.md](phase-6/047-semantic-processing-job-health.md) `[baseline shipped]` Semantic processing job health checks
- [048-message-artifact-semantic-source-contract.md](phase-6/048-message-artifact-semantic-source-contract.md) `[baseline shipped]` Message and artifact semantic source contracts
- [049-apple-reminders-writeback-boundary.md](phase-6/049-apple-reminders-writeback-boundary.md) `[baseline shipped]` Apple Reminders fail-closed writeback boundary
- [050-apple-reminders-operator-evidence.md](phase-6/050-apple-reminders-operator-evidence.md) `[baseline shipped]` Apple Reminders operator evidence
- [051-semantic-source-kind-diagnostics.md](phase-6/051-semantic-source-kind-diagnostics.md) `[baseline shipped]` Semantic source-kind diagnostics
- [052-conflict-summary-diagnostics.md](phase-6/052-conflict-summary-diagnostics.md) `[baseline shipped]` Conflict summary diagnostics
- [053-system-diagnostics-surface.md](phase-6/053-system-diagnostics-surface.md) `[baseline shipped]` Web System diagnostics surface
- [054-recall-context-message-artifact-filter.md](phase-6/054-recall-context-message-artifact-filter.md) `[baseline shipped]` Recall context message and artifact filter
- [055-recall-focus-message-artifact-provenance.md](phase-6/055-recall-focus-message-artifact-provenance.md) `[baseline shipped]` Recall focus message and artifact provenance IDs
- [056-semantic-contract-fixture-alignment.md](phase-6/056-semantic-contract-fixture-alignment.md) `[baseline shipped]` Semantic contract fixture alignment
- [057-system-semantic-source-breakdown.md](phase-6/057-system-semantic-source-breakdown.md) `[baseline shipped]` Web System semantic source breakdown
- [058-phase-6-ticket-index-alignment.md](phase-6/058-phase-6-ticket-index-alignment.md) `[baseline shipped]` Top-level Phase 6 ticket index alignment
- [059-semantic-source-doctor-check.md](phase-6/059-semantic-source-doctor-check.md) `[baseline shipped]` CLI doctor semantic source-kind counts
- [065-now-task-lane-local-completion.md](phase-6/065-now-task-lane-local-completion.md) `[baseline shipped]` Now task-lane local completion when external writeback is unavailable
- [066-provider-secret-store-boundary.md](phase-6/066-provider-secret-store-boundary.md) `[baseline shipped]` Provider secrets read and write through a narrow local secret-store boundary
- [067-now-command-service-transaction.md](phase-6/067-now-command-service-transaction.md) `[baseline shipped]` Now task mutations move from route handlers into transactional service commands
- [068-runtime-public-route-inventory.md](phase-6/068-runtime-public-route-inventory.md) `[baseline shipped]` Runtime API docs and tests match the live public route inventory
- [069-client-sync-action-write-integrity.md](phase-6/069-client-sync-action-write-integrity.md) `[baseline shipped]` Client sync action results reflect required lifecycle and provenance writes
- [070-storage-json-corruption-surfacing.md](phase-6/070-storage-json-corruption-surfacing.md) `[baseline shipped]` Durable JSON parse failures surface as storage corruption instead of silent empty values
- [071-storage-error-boundary-classification.md](phase-6/071-storage-error-boundary-classification.md) `[baseline shipped]` Storage errors map to stable API error classes at the app boundary

## Phase 7: Hybrid Duplex Voice Runtime

Ticket pack: [phase-7/README.md](phase-7/README.md)

- [045-duplex-architecture-reconfirmation.md](phase-7/045-duplex-architecture-reconfirmation.md) `[baseline shipped]` Reconfirmed hybrid Apple/Rust ownership, first implementation files, proof surfaces, and iOS/watch validation gates
- [046-rust-speech-engine-spine.md](phase-7/046-rust-speech-engine-spine.md) `[baseline shipped]` Portable Rust speech-engine state and service wrapper for buffers, turn state, cancellation, and proof seams
- [047-proving-adapter-duplex-loop.md](phase-7/047-proving-adapter-duplex-loop.md) `[baseline shipped]` Fake-audio harness proof for duplex turn, barge-in, cancellation, recovery, and terminal paths
- [048-ios-duplex-bridge-device-proof.md](phase-7/048-ios-duplex-bridge-device-proof.md) `[in progress]` iOS on-device speech bridge proof against shared duplex semantics with real-device evidence
- [049-watch-duplex-proxy-companion-proof.md](phase-7/049-watch-duplex-proxy-companion-proof.md) `[in progress]` Watch companion/proxy proof for shared duplex semantics without watch-only engine authority
- [050-phone-companion-node-enrollment.md](phase-7/050-phone-companion-node-enrollment.md) `[implemented-pending-manual-revoke-repair-proof]` Phone-to-desktop companion pairing with phone-owned identity, local trust custody, and separated trust/reachability state

## Phase 8: Supervised External Runtime And SDK Closure

Ticket pack: [phase-8/README.md](phase-8/README.md)

- [050-connect-activation-contract.md](phase-8/050-connect-activation-contract.md) `[baseline shipped]` Authenticated connect lifecycle contract and operator runtime route baseline
- [051-wasm-host-abi-contract.md](phase-8/051-wasm-host-abi-contract.md) `[baseline shipped]` Component Model host ABI and deny-by-default sandbox contract, with runtime embedding still behind duplex voice
- [052-external-sdk-protocol-fixtures.md](phase-8/052-external-sdk-protocol-fixtures.md) `[baseline shipped]` Versioned external SDK protocol fixtures and acceptance gates before SDK/transport expansion

## Queue Maintenance Rules

- Prefer extending an existing ticket when the boundary is already clear.
- Add a new ticket only when the work introduces a new seam, abstraction, or milestone that deserves independent ownership.
- Keep ticket names concrete and boundary-oriented rather than aspirational.
- Close or merge stale ticket concepts instead of leaving parallel plans to drift.
