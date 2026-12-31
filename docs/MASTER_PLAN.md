# Vel master plan

**Single source of truth for product direction, priorities, milestones and implementation status.** Reconciled December 2026 against local main at `a7f23d6c`.

Vel should help someone return to a meaningful idea after weeks away, without clearing a backlog first. It should also pursue a question of its own and explain what changed its view. These are the two tests of the [familiar proposal](future/familiar.md).

| Track | Next question | Evidence needed |
| --- | --- | --- |
| [Personal use](#personal-use) · M1–M6 | Can I trust Vel with an idea? | Capture a fictional note, quit completely, reopen the same isolated store and find it exactly once. |
| [Independent cognition](#independent-cognition) · M7 | Does a second perspective improve recall or introduce a false connection? | Compare one model with two independent perspectives on the same fictional memories. Preserve disagreement and negative results. |
| [Distribution](#distribution) · M8 | Would another person benefit? | Revisit only after repeated personal use and a separate product decision. |

M7 runs alongside M1 from the outset. Its number preserves the original roadmap labels. Neither track waits for the other to finish. A shared test fixture can serve both. Adoption into daily use requires separate review.

**How to read status.** Implemented means source or recorded checks support the named capability. Partial means a boundary, workflow or proof is missing. Planned describes intended work. Unscheduled items are options. The baseline is a records review, with no fresh runtime, account or physical-device verification. A completed component alone never closes an outcome.

## Personal use

### M1 — Trustworthy personal memory

**Partial · first acceptance test.** Capture a thought without assigning a project, category or date. Keep its source and leave it free of deadlines.

**V01 · Storage persistence verified.** The [regression test](../crates/vel-storage/tests/capture_persistence.rs) closes and reopens file-backed SQLite using [fictional capture A](../crates/vel-storage/tests/fixtures/familiar_v1.json). Exactly one capture retained its ID, text, source device and type. Against `da781329` with V01 applied, the focused test and all 112 storage tests passed offline on Linux with Rust 1.99.1 (`cargo test --locked --offline -p vel-storage`). Full application restart and backup recovery remain open.

| Capability | Evidence and remaining work |
| --- | --- |
| Capture and recall | Implemented local SQLite persistence, CLI and web capture, recent items, full-text search, semantic indexing, source filters and provenance for messages and artifacts. Verify the complete restart path. |
| Knowledge organization | Implemented journals, project context and project synthesis. People and alias links are partial. Richer relationships belong to M2. |
| Startup and recovery | Early [argument dispatch](../crates/veld/src/main.rs) and [flag tests](../crates/veld/tests/cli_flags.rs) are present. [Backup packs](user/backup-and-restore.md) support creation, inspection, verification and manual restore. Prove recovery on a fresh synthetic store. |
| Privacy | Authenticated routes, capability checks, secret mediation, audit, redaction and writeback safeguards exist. Verify source opt-in, pause, inspection, correction, export and deletion through derived indexes. Personal processing must wait if local indexing, transcription or reasoning is unavailable. |

**Exit test.** In a disposable offline environment without personal paths, credentials or integrations, capture one unique fictional phrase. Confirm it once, fully quit, reopen the same store, then search by exact marker and descriptive words. Compare identity, text and source. Restore a backup separately and repeat. Verify correction and deletion remove stale search results. Stop on external access or unexpected writes. Live startup requires separate authorization.

### M2 — Return to an idea

**Partial.** Retrieval exists. [Weekly synthesis](../crates/veld/src/services/synthesis.rs) counts captures toward eligibility but leaves the fetched content unused in the synthesis body. A weekly artifact alone does not prove rediscovery.

**Next.** Connect an old note to a new one, cite both and explain why now. Offer at most one useful weekly connection. Stay quiet when evidence is weak. Explore richer graph relationships after the simple comparison works.

**Exit test.** Use a related pair and a plausible distractor. Verify source accuracy, disagreement and distinct consequences for “keep thinking”, “leave it alone”, “forget this” and “make a task”. Only the last may open an M5 preview. No choice silently delegates work. Reuse this case in M7.

### M3 — A daily companion

**Partial.** The [daily loop](user/daily-use.md) has morning orientation, standup, overdue review, planning profiles, check-ins, current context, availability, risk and uncertainty, reflow, nudges, suggestions and evening review.

- **Implemented.** Now, Inbox, Threads and System cover current work, intake, conversations and configuration. Commitments support scheduling, recurrence and completion. [Local tasks](tickets/phase-7/068-local-task-runtime-without-todoist.md) work without Todoist. Web and iPhone support task creation and editing.
- **Implemented in the web Now surface.** Failed current-state reads show a retryable unavailable state rather than an empty day. Rejected task-lane moves restore the previous local view, report that the move was not confirmed, and reread the backend without retrying the mutation. Focused synthetic web regressions cover both; physical-device and live-service acceptance remain separate.
- **Implemented.** Persistent multimodal conversations, context grounding, operator profiles, local model and OpenAI configuration, call mode, readiness diagnostics, retry, cancellation and capability visibility. Provider availability grants no permission to export private context.
- **To prove.** Ask what deserves attention at waking. Explain interruptions, honor quiet periods and “less of this”, allow an evening handoff and quietly expire missed check-ins. Preserve deliberate commitments separately from disposable prompts.

**Exit test.** Simulate a day and a month away. Return directly to a meaningful idea with its original context. Confirm missed prompts stay expired. Measure interruptions and review time before claiming the routine saves attention.

### M4 — Voice and device continuity

**Partial.** The daemon, CLI and responsive web client are the strongest baseline. [Apple work](tickets/apple/README.md) includes iPhone task and composer controls, inline microphone, Watch glance and voice controls, bedtime wind-down, sleep and wake signals, AlarmKit and a morning briefing. iPad layout, accessibility, native settings and physical-device polish still need review.

The [voice implementation](#phase-7-hybrid-duplex-voice-runtime) includes a Rust engine, simulated turns, interruption, cancellation and recovery. Apple owns audio sessions and permissions. Phone enrollment, LAN discovery, Tailscale support and companion refresh exist. Watch stays a compact companion. Full multi-device conflict resolution remains partial.

**Exit test.** Prove live duplex interruption and recovery on iPhone, paired Watch handoff, [alarm stop and snooze through spoken briefing](tickets/apple/057-ios-alarmkit-device-proof.md), offline reconciliation and phone revocation followed by repair. Record device and OS evidence separately from simulator results.

### M5 — Trusted delegation

**Partial.** Manual workflows, skills, policy and grant checks, tool execution, durable runs, artifacts, dry runs, traces, replay, supervised Connect instances, leases and termination exist. The [agent CLI](tickets/phase-8/053-agent-native-cli-contract.md), Rust SDK, protocol fixtures and sandbox host contract provide a foundation. Wider SDK transports, direct WASM embedding and a possible Idvisor workspace through Zellij remain future work.

**Exit test.** Preview the smallest payload, destination, agent and scope. Require explicit approval before sending. A Paperclip handoff may contain the selected deliverable only. Keep raw memories, health data, conversations, private reasons and research journals out of hosted prompts, tickets and logs. Retry without duplication, attach status to the original idea by opaque ID, retain a local receipt and prove revocation blocks future access. Identify copies already shared.

### M6 — Knowledge sources and portability

**Partial.** [Integration guide](user/integrations/README.md) describes setup and write limits. No account connection is implied.

| Area | Present today | Remaining or optional |
| --- | --- | --- |
| Calendar and tasks | Google Calendar OAuth, optional Todoist sync, scoped writeback and conflicts | Broader ordering and conflict resolution across clients |
| Local sources | ICS, notes, vaults and snapshots of tasks, activity, health, Git, messages, reminders and transcripts | More reliable Apple exports and background ingestion |
| External actions | Bounded GitHub issue actions, email drafts and confirmed sending, Apple Reminders write boundary | Verify each provider's permissions, conflict reporting and withdrawal independently |
| [Backlog](../.planning/BACKLOG.md) | Candidate ideas only | BL-001 Home Assistant, BL-002 Contacts, Drive, Docs, Sheets, broader Gmail, Gemini and document pickers, BL-003 model routing and budget discovery, BL-004 file and credential handoff, BL-005 reading and media tracking |
| Portability | Manual backup and local exports | [NAS and cold storage](future/nas-backup-and-cold-storage-export-spec.md), [desktop packaging](tauri-desktop-spec.md) |

**Exit test.** For each promoted source, show where data came from, how fresh it is, what may leave the device and how to disconnect it. Demonstrate continued local use after disconnection. Keep writeback disabled by default.

## Independent cognition

### M7 — A familiar with an inquiry of its own

**Parallel track · planned experiments, implemented evaluation tools.** Deterministic day simulation, model-based evaluation, run artifacts and traces are available. These tools have yet to demonstrate independent inquiry or continuity. Follow the [supervised modification contract](cognitive-agent-architecture/cognition/self-awareness-and-supervised-self-modification.md).

| Milestone | Question and acceptance evidence |
| --- | --- |
| M7.1 · Compare perspectives alongside M1–M2 | Freeze fictional memories with a true connection, a misleading similarity and a correction. Compare one model with two independent perspectives under equal resource limits. Measure citation accuracy, useful novelty, unsupported claims, revision after correction, interruption burden and compute cost. Preserve dissent and null results. |
| M7.2 · Maintain a perspective alongside M2–M3 | Separate the person's world, shared history and Vel's evolving perspective. Distinguish observations, quotations, inferences and speculation. In a private research journal, record a question Vel originated, evidence it pursued, what changed its view and what remains uncertain. Recheck after a simulated absence. |
| M7.3 · Test continuity alongside M3–M4 | Keep one recognizable conversational presence. Compare a primary model with tools, durable perspectives and temporary groups. Preserve minority objections that change decisions. Repeat the baseline after a model change. Treat personality and continuity as research questions. Neither establishes subjective experience. |
| M7.4 · Recommend changes alongside M5 | Record hypothesis, baseline, changed variable, outcome, objections, recommendation and rollback. Vel may challenge a plan or recommend rejecting an upgrade. Restore the prior snapshot and verify it. Adoption, permissions, spending and deployment remain human decisions. |

**Operating limits.** Use an explicit local resource allowance, disposable workspaces, synthetic inputs, no production credentials and no network by default. Stop at the limit. Preserve negative results. A roadmap entry grants no execution or spending authority. Independent Mimesis evaluation, including harms and null results, requires separate consent.

**V02 · Synthetic scoring verified.** Against `26a3a8e608d9c4c65922f5012f533fa8f351a53f`, the [standard-library scoring checks](../tests/vel_backlog/test_v02_scoring.py) passed 14 unittest cases offline with Python 3.13.5. Reproduce with `python3 -I -S -m unittest discover -s tests/vel_backlog -v` using an installed native interpreter. The checks reuse fictional fixture V1, require exact A/B citations, reject C as support and require D to change the venue to the library while retaining the observatory as beneficiary. All 14 cases also passed in an isolated offline Linux review. These controls score structured answers only. They do not evaluate arbitrary prose or demonstrate model cognition.

The test module specifies equal per-arm input, output, call and time ceilings for a later one-versus-two comparison, retaining both answers and dissent without a model judge. No inference or comparison was run. The next M7.1 check requires separate authorization to compare both approaches and record actual costs, novelty, unsupported claims and interruptions. Adoption remains open. Personal-use evidence is unchanged.

**Exit test.** Can Vel show an inquiry it chose, trace its reasoning to evidence, revise a claim after correction and explain why it would keep or reject a change? Review this independently of whether the personal-use track has shipped.

## Distribution

### M8 — Productization decision

**Unscheduled.** Consider an Opertus product only after repeated personal use succeeds. Commercial use and research participation require separate choices. Candidates include simpler installation and onboarding, linked-device identity and hosted authentication (BL-006), optional [hosted signalling, backup and dashboard](future/hosted-v1-signalling-backup-dashboard-spec.md), multi-transport mesh routing and capability sync, SDK and sandbox hardening, and independent usability testing.

**Decision test.** Can a new user install, understand, recover and benefit from Vel without engineering assistance or surrendering control of local data?

## Maintaining the roadmap

Update the relevant milestone here whenever priorities, scope or evidence change. Record the revision, exact result, test environment, remaining gap and next acceptance check. Link a ticket or report for reproduction. Keep synthetic, simulator, physical-device and repeated-use results distinct. When evidence conflicts, mark the disputed capability partial until reconciled.

Release archives, GSD records, proposals, tickets and task boards supply evidence and execution details. Resolve conflicts here. The engineering sections below retain original phase IDs and contracts. Their historical queue order does not schedule current work.

## Release history

| Release or revision | Reconciled outcome |
| --- | --- |
| v0.1–0.4.x | Initial archive, daily MVP, canonical Now and client mesh, then shell and UI conformance |
| v0.5–0.5.2 | Core rewrite, governed writes, client reconnection and operator surfaces |
| v0.5.3–0.5.6 | Design system, web implementation, API and interaction polish, then single-node MVP |
| v0.5.7 | Voice deferred in this release. Later Phase 7 implemented the engine and partial device bridges |
| v0.5.8 / GSD M001 | Planning compatibility bridge closed. Full tool equivalence remains unproven. M001 is unrelated to personal-use M1 |
| Subsequent work | Architecture cleanup, local tasks, wake and sleep loops, Apple UX and agent CLI. See [tickets](tickets/README.md) and [release records](../.planning/MILESTONES.md) |
| December recovery | `3019b91d` restored responsive layout, error nudges and writeback safeguards. `1ed1f1e2` corrected message destinations and regression tests. `a7f23d6c` handles arguments before normal startup. Prior isolated checks do not certify the combined live system |

## High-Level Status Summary

Historical architecture baseline. The outcome milestones above govern current priorities.

| Phase | Status | Focus |
| :--- | :--- | :--- |
| **v0.2: True MVP** | **[SHIPPED]** | Closed the strict operator loop, Rust-owned contracts, and thin-shell architecture. |
| **v0.3: Canonical Now Surface And Client Mesh** | **[SHIPPED]** | Closed the canonical compact Now contract, Rust-owned transport/core lane, and cross-platform parity baseline. |
| **Phase 1** | **[COMPLETE]** | Monolith decomposition and structural foundations. |
| **Phase 2** | **[CLOSED / RE-SCOPED]** | Distributed swarm baseline shipped; unfinished sync ordering, guided onboarding, and external connect work moved to Phases 5, 6, and 8. |
| **Phase 3** | **[COMPLETE]** | Deterministic verification, tracing, and reasoning eval closure. |
| **Phase 4** | **[CLOSED / RE-SCOPED]** | Semantic/broker/protocol baselines shipped; unfinished graph expansion, direct WASM guest runtime, and external SDK transport work moved to Phases 6 and 8. |
| **Phase 5** | **[COMPLETE / FOLLOW-UPS PLANNED]** | Local harness and operator runtime MVP shipped; post-MVP conversational-agent usability hardening is queued. |

Milestones `v0.2` and `v0.3` are now archived in [`.planning/milestones/v0.2-ROADMAP.md`](../.planning/milestones/v0.2-ROADMAP.md) and [`.planning/milestones/v0.3-ROADMAP.md`](../.planning/milestones/v0.3-ROADMAP.md). `0.4.x`, `0.5`, `0.5.1`, and `0.5.2` are now closed. `0.5.2` completed the operator-surface embodiment line on top of the frozen `0.5` backend and truthful `0.5.1` client boundary:

- [`.planning/milestones/v0.5-core-rewrite/ROADMAP.md`](../.planning/milestones/v0.5-core-rewrite/ROADMAP.md)
- [`.planning/milestones/v0.5-core-rewrite/65-MILESTONE-EVIDENCE.md`](../.planning/milestones/v0.5-core-rewrite/65-MILESTONE-EVIDENCE.md)
- [`.planning/milestones/v0.5.1-client-reconnection/ROADMAP.md`](../.planning/milestones/v0.5.1-client-reconnection/ROADMAP.md)
- [`docs/cognitive-agent-architecture/architecture/0.5.1-truthful-surface-doctrine.md`](cognitive-agent-architecture/architecture/0.5.1-truthful-surface-doctrine.md)
- [`.planning/milestones/v0.5.1-ROADMAP.md`](../.planning/milestones/v0.5.1-ROADMAP.md)
- [`.planning/v0.5.1-MILESTONE-AUDIT.md`](../.planning/v0.5.1-MILESTONE-AUDIT.md)
- [`.planning/milestones/v0.5.2-ROADMAP.md`](../.planning/milestones/v0.5.2-ROADMAP.md)
- [`.planning/v0.5.2-MILESTONE-AUDIT.md`](../.planning/v0.5.2-MILESTONE-AUDIT.md)
- [`docs/cognitive-agent-architecture/architecture/0.5.2-operator-surface-doctrine.md`](cognitive-agent-architecture/architecture/0.5.2-operator-surface-doctrine.md)
- [`docs/cognitive-agent-architecture/architecture/0.5.2-apple-client-handoff.md`](cognitive-agent-architecture/architecture/0.5.2-apple-client-handoff.md)

Engineering identifiers

- shipped releases use semver, for example `0.3.0`
- in-flight roadmap work stays inside a release line, for example `0.5.0-beta`
- execution slices may be referenced as `<major>.<minor>.<phase>.<plan>`, for example `0.5.57.1`
- the existing integer phase directories remain valid historical identifiers and should not be renumbered retroactively

The shipped MVP is described in `docs/product/mvp-operator-loop.md`, while post-`v0.2` `Now` behavior is now governed by `docs/product/now-surface-canonical-contract.md`. Durable architecture authority continues in `docs/cognitive-agent-architecture/architecture/cross-surface-core-and-adapters.md` and `docs/cognitive-agent-architecture/architecture/now-surface-rust-core-contract.md`.

Current platform-surface migration priority is iPhone/iOS web ergonomics first, iPad split-shell ergonomics second, and Apple Watch only as a reduced edge client. The watch surface is intentionally limited to active nudges, compact state, quick capture/signals, and keyboard or voice-transcript append into an existing active thread. It must not grow watch-local synthesis, policy, planner logic, project/settings administration, broad thread management, or credential/tool authority; unsupported follow-through should hand off to iPhone or Mac. Active implementation details live in `docs/tickets/phase-5/039-webui-ios-ipados-watch-plan.md`, and the durable watch boundary lives in `docs/cognitive-agent-architecture/apple/apple-watch-edge-client-contract.md`.

---

## Agentic Infrastructure & Developer Experience (ADX)
**Goal**: Make Vel the premier platform for autonomous agent development by providing high-signal tooling, standardized protocols, and a safe execution sandbox.

1.  **Standardized Ticket Implementation**: Every task is defined by a technical, "agent-optimized" ticket in `docs/tickets/`.
2.  **Implementation Protocol**: Autonomous coding agents follow the **`docs/templates/agent-implementation-protocol.md`**.
3.  **Execution-Backed Verification**: Agent output is not trusted until it has been tested, executed, or manually verified through a real surface.
4.  **Capability Mediation**: Agents should use scoped capabilities, brokered requests, and secret indirection instead of prompt-visible raw credentials.
5.  **Execution Observability**: Agent runs, handoffs, external calls, and major workflow transitions should produce stable run IDs, traces, or equivalent event linkage.
6.  **Cross-Cutting Trait Discipline**: New subsystem work should explicitly account for modularity, accessibility, configurability, logging, rewind/replay, and composability.
7.  **Canonical Contracts First**: Schema docs, manifests, config templates, and architecture contracts should be defined before broad cross-layer implementation work.
8.  **Unified Agent SDK**: Provide a `vel-agent-sdk` for building new "Limbs" that can safely interact with the "Brain."
9.  **Local LLM Eval Harness**: Automated verification of agent reasoning using a "Judge" model, paired with deterministic and execution-backed checks.

---
## Architecture Lock-In Queue (historical)

The original queue in `docs/tickets/architecture-first-parallel-queue.md` used these execution boards for scope and ownership.
- `docs/tickets/phase-2/parallel-execution-board.md`
- `docs/tickets/phase-3/parallel-execution-board.md`
- `docs/tickets/phase-4/parallel-execution-board.md`

The minimum phase-1 architecture lock-in lane is:

- `011-documentation-truth-repair.md`
- `018-cross-cutting-system-traits-baseline.md`
- `020-documentation-catalog-single-source.md`
- `021-canonical-schema-and-config-contracts.md`
- `022-data-sources-and-connector-architecture.md`
- `023-self-awareness-and-supervised-self-modification.md`
- `024-machine-readable-schema-and-manifest-publication.md`
- `025-config-and-contract-fixture-parity.md`

Primary outcome:
- docs, schemas, manifests, templates, and self-awareness contracts are canonical before deeper runtime spread.

---

## Phase 1: Structural Foundations & Monolith Decomposition
**Current Status: [COMPLETE]**

### 1.1 Storage Repository Pattern & Transaction Lifecycles **[COMPLETE]**
*   *Ticket*: `001-storage-modularization.md`

### 1.2 The "Pure Core" & Typed Context Mandate **[COMPLETE]**
*   *Ticket*: `002-typed-context-transition.md`

### 1.3 Service/DTO Boundary & Standardized Error Handling **[COMPLETE]**
*   *Ticket*: `003-service-dto-layering.md`

### 1.4 Documentation Truth Repair & Architecture Mapping **[COMPLETE]**
*   *Ticket*: `011-documentation-truth-repair.md`

### 1.5 Auth-By-Default HTTP Surfaces & Deny-By-Default Routing **[COMPLETE]**
*   *Ticket*: `015-http-surface-auth-hardening.md`

### 1.6 Cross-Cutting Trait Baseline & Subsystem Audit **[COMPLETE]**
*   *Ticket*: `018-cross-cutting-system-traits-baseline.md`

### 1.7 Documentation Catalog Single Source & Surface Parity **[COMPLETE]**
*   *Ticket*: `020-documentation-catalog-single-source.md`

### 1.8 Canonical Schemas, Config Contracts & Templates **[COMPLETE]**
*   *Ticket*: `021-canonical-schema-and-config-contracts.md`

### 1.9 Canonical Data Sources, Integrations & Connector Contracts **[COMPLETE]**
*   *Ticket*: `022-data-sources-and-connector-architecture.md`

### 1.10 Self-Awareness, Repo Visibility & Supervised Self-Modification **[COMPLETE]**
*   *Ticket*: `023-self-awareness-and-supervised-self-modification.md`

### 1.11 Machine-Readable Contract Manifest Publication **[COMPLETE]**
*   *Ticket*: `024-machine-readable-schema-and-manifest-publication.md`

### 1.12 Config Template And Fixture Parity **[COMPLETE]**
*   *Ticket*: `025-config-and-contract-fixture-parity.md`

### Evidence Dashboard

- See the consolidated evidence tracker for phase-1 status + proof: [docs/tickets/phase-1/phase-1-evidence-matrix.md](tickets/phase-1/phase-1-evidence-matrix.md)

---

## Phase 2: Distributed State, Offline Clients & System-of-Systems
**Current Status: [CLOSED / RE-SCOPED]**

Execution board: `docs/tickets/phase-2/parallel-execution-board.md`

Phase 2 shipped meaningful baseline work but did not fully close its original scope. The execution board and ticket files remain as historical implementation records only. Unfinished original-scope work is re-scoped into later phases so no active roadmap work remains before Phase 5.

### 2.1 Pluggable Signal Ingestion & Context Reducer Pipeline **[COMPLETE]**
*   *Ticket*: `004-signal-reducer-pipeline.md`
*   *Status*: complete — historical implementation lane only.

### 2.2 Sync Ordering & Conflict Resolution Baseline **[RE-SCOPED]**
*   *Ticket*: `005-hlc-sync-implementation.md`
*   *Status*: re-scoped — the live tree does not show the promised `NodeIdentity` / ordering primitive baseline. Deterministic multi-client reconciliation follow-on now belongs to Phase 6.

### 2.3 Agent Connect Launch Protocol & Supervision **[RE-SCOPED]**
*   *Ticket*: `006-connect-launch-protocol.md`
*   *Status*: re-scoped — live `/v1/connect` routes still return `deny_undefined_route`. External connect/auth transport and delegated-runtime launch closure now belong to Phase 8.

### 2.4 Tester-Readiness Onboarding & Node Discovery **[RE-SCOPED]**
*   *Ticket*: `012-tester-readiness-onboarding.md`
*   *Status*: re-scoped — guided linking (`vel node link`, pairing token flow, web/CLI wizard) is not present in the live tree. User-facing multi-client linking closure now belongs to Phase 5.

### 2.5 Capability Broker & Secret Mediation **[COMPLETE]**
*   *Ticket*: `016-capability-broker-secret-mediation.md`
*   *Status*: complete — historical implementation lane only.

### 2.6 Operator Surface Accessibility & Effective Config Clarity **[COMPLETE]**
*   *Ticket*: `019-operator-accessibility-config-clarity.md`
*   *Status*: complete — historical implementation lane only.

---

## Phase 3: Deterministic Verification & Continuous Alignment
**Current Status: [COMPLETE]**

Execution board: `docs/tickets/phase-3/parallel-execution-board.md`

Phase 3 is complete and closed. The execution board and ticket files remain as historical implementation records only. No remaining roadmap work exists before Phase 5.

### 3.1 The Deterministic Replay Engine (Day-Simulation Harness) **[COMPLETE]**
*   *Ticket*: `007-day-simulation-harness.md`

### 3.2 LLM-as-a-Judge Evaluation Pipeline (Evals) **[COMPLETE]**
*   *Ticket*: `008-llm-eval-pipeline.md`

### 3.3 Execution Tracing, Handoff Telemetry & Reviewability **[COMPLETE]**
*   *Ticket*: `017-execution-tracing-reviewability.md`

### 3.4 Comprehensive User Documentation & Support Wiki **[COMPLETE]**
*   *Ticket*: `013-user-documentation-architecture.md`

---

## Phase 4: Autonomous Swarm, Graph RAG & Zero-Trust Execution
**Current Status: [CLOSED / RE-SCOPED]**

Execution board: `docs/tickets/phase-4/parallel-execution-board.md`

Phase 4 shipped contract and runtime baselines, but did not fully close the original scope of graph memory, direct WASM guest execution, or external SDK/connect transport. The execution board and ticket files remain as historical implementation records only. That unfinished work is re-scoped into later phases so no active roadmap work remains before Phase 5.

### 4.1 Semantic Memory & Graph RAG **[RE-SCOPED]**
*   *Ticket*: `009-semantic-memory-rag.md`
*   *Status*: re-scoped — the live tree ships a capture-backed local semantic baseline with provenance, not full graph expansion. Richer entity/link indexing now belongs to Phase 6.

### 4.2 Zero-Trust WASM Agent Sandboxing **[RE-SCOPED]**
*   *Ticket*: `010-wasm-agent-sandboxing.md`
*   *Status*: re-scoped — the live tree ships a deny-by-default host executor over decoded ABI envelopes, not the direct WASM guest runtime promised by the ticket. That follow-on now belongs to Phase 8.

### 4.3 Swarm Execution SDK & Contract **[RE-SCOPED]**
*   **Goal**: Provide a first-class SDK for external agents to communicate with Vel.
*   **Ticket**: `014-swarm-execution-sdk.md`
*   *Status*: re-scoped — the Rust SDK/protocol baseline exists, but live external connect/auth transport is not exposed. External limb runtime closure now belongs to Phase 8.

---

## Phase 5: Local Harness & Operator Runtime MVP
**Current Status: [COMPLETE / POST-MVP FOLLOW-UPS PLANNED]**

Phase 5 opens the local-first harness lane for a single-operator runtime baseline before distributed execution expansion. The first slice is a v0.1 ticket pack that prioritizes canonical run/event truth, policy-gated execution, explainability surfaces, and security/observability hardening.

### 5.1 Canonical Run/Event and Storage Foundations **[COMPLETE]**
*   *Ticket*: `026-core-run-event-schema.md`
*   *Ticket*: `027-sqlite-run-store.md`
*   *Ticket*: `028-artifact-store.md`

### 5.2 Policy, Capability, and Tool Execution Boundaries **[COMPLETE]**
*   *Ticket*: `029-policy-config-loader.md`
*   *Ticket*: `030-capability-resolution-engine.md`
*   *Ticket*: `031-tool-runner-abstraction.md`
*   *Ticket*: `032-mutation-protocol-discipline.md`

### 5.3 Runtime Orchestration and Operator Surfaces **[COMPLETE]**
*   *Ticket*: `033-llm-provider-interface.md`
*   *Ticket*: `034-vel-run-command.md`
*   *Ticket*: `035-vel-dry-run-command.md`
*   *Ticket*: `036-explainability-history-commands.md`
*   *Follow-up*: `041-llm-env-token-autodetect.md` — direct OpenAI API profiles can use daemon-held env tokens without exposing token values to web clients.

### 5.4 Release-Critical Hardening **[COMPLETE]**
*   *Ticket*: `037-security-observability-hardening.md`

### 5.5 Morning Standup Overdue-Task Workflow **[BASELINE SHIPPED]**
*   *Ticket*: `038-standup-overdue-workflow-slice.md`

### 5.6 Responsive Platform Surface Baseline **[BASELINE SHIPPED]**
*   *Ticket*: `039-webui-ios-ipados-watch-plan.md`
*   *Status*: baseline shipped — iOS/iPadOS responsive web work, reduced watch edge-client scope, and related checklist evidence are recorded in the Phase 5 ticket pack. Further platform expansion remains future scheduled work, not implicit active scope.
*   *Follow-up*: `docs/tickets/apple/` — native iOS/iPadOS surface cleanup is now scheduled as a focused Apple ticket pack for web-parity information architecture, SwiftUI decomposition, keyboard ergonomics, pairing/System cleanup, and real-device screenshot verification.

### 5.7 Conversational Agent Usability **[COMPLETE]**
*   *Ticket*: `045-chat-first-run-health-and-repair.md`
*   *Ticket*: `046-conversation-agent-smoke-proof.md`
*   *Ticket*: `047-assistant-turn-status-retry-and-cancel.md`
*   *Ticket*: `048-assistant-capability-policy-surface.md`
*   *Status*: complete — first-run model readiness, daily-use smoke proof, assistant turn lifecycle/retry/cancel state, and assistant capability policy surface are implemented and verified in the Wave 8 ticket pack.

---

## Phase 6: Local Memory, Sync, And Recall Expansion
**Current Status: [IN PROGRESS / NEXT WAVE SELECTION]**

Phase 6 owns the local-first follow-through from re-scoped Phase 2 and Phase 4 work: deterministic sync ordering, conflict visibility, and richer memory/recall. It must not introduce mandatory cloud dependencies or skip contract locks before schema/runtime changes.

### 6.1 Sync Ordering And Conflict Prerequisites **[BASELINE SHIPPED]**
*   *Ticket*: `040-sync-ordering-prerequisites.md`
*   *Status*: shipped — `NodeIdentity` and `OrderingStamp` are canonicalized in `vel-core`, existing ordering metadata seams are documented, and the first Todoist conflict-proof flow is named.

### 6.2 Semantic Memory Contract Lock **[BASELINE SHIPPED]**
*   *Ticket*: `041-semantic-memory-contract-lock.md`
*   *Status*: shipped — the local sparse-token semantic profile, source-object set, rebuild behavior, and retrieval diagnostics contract are locked for the current baseline.

### 6.3 Todoist Ordering Conflict Proof **[BASELINE SHIPPED]**
*   *Ticket*: `042-todoist-ordering-conflict-proof.md`
*   *Status*: shipped — queued Todoist writeback ordering stamps are compared against latest upstream task observations, and upstream-wins cases open `UpstreamVsLocal` conflicts without network access or schema changes.

### 6.4 Ordering Conflict Operator Evidence **[BASELINE SHIPPED]**
*   *Ticket*: `043-ordering-conflict-operator-evidence.md`
*   *Status*: shipped — conflict action items surface local/upstream ordering stamp evidence when the conflict payload includes it.

### 6.5 Semantic Recall Profile Diagnostics **[BASELINE SHIPPED]**
*   *Ticket*: `044-semantic-recall-profile-diagnostics.md`
*   *Status*: shipped — semantic hits and recall-context packs now carry persisted embedding model and revision for each hit.

### 6.6 Semantic Index Profile Health **[BASELINE SHIPPED]**
*   *Ticket*: `045-semantic-index-profile-health.md`
*   *Status*: shipped — storage reports semantic index profile counts and `vel doctor` warns when multiple embedding model/revision profiles are present.

### 6.7 Semantic Index Profile Diagnostics API **[BASELINE SHIPPED]**
*   *Ticket*: `046-semantic-index-profile-diagnostics-api.md`
*   *Status*: shipped — operator diagnostics include semantic index profile counts for browser/client inspection.

### 6.8 Semantic Processing Job Health **[BASELINE SHIPPED]**
*   *Ticket*: `047-semantic-processing-job-health.md`
*   *Status*: shipped — storage reports processing-job status counts and `vel doctor` surfaces failed capture-ingest jobs without changing processing-job execution semantics.

### 6.9 Message And Artifact Semantic Source Contract **[BASELINE SHIPPED]**
*   *Ticket*: `048-message-artifact-semantic-source-contract.md`
*   *Status*: shipped — storage rebuilds now index supported message text and allowlisted artifact metadata as semantic sources with provenance, without reading artifact bytes or following storage URIs.

### 6.10 Apple Reminders Writeback Boundary **[BASELINE SHIPPED]**
*   *Ticket*: `049-apple-reminders-writeback-boundary.md`
*   *Status*: shipped — reminder writeback now has an explicit test-backed fail-closed boundary: without a configured local snapshot executor, intents are queued and linked to `ExecutorUnavailable` conflicts instead of implying native Apple mutation.

### 6.11 Apple Reminders Operator Evidence **[BASELINE SHIPPED]**
*   *Ticket*: `050-apple-reminders-operator-evidence.md`
*   *Status*: shipped — Reminders executor-unavailable conflicts now surface explicit `executor` evidence in operator action items, including the missing `local_snapshot` executor.

### 6.12 Semantic Source Kind Diagnostics **[BASELINE SHIPPED]**
*   *Ticket*: `051-semantic-source-kind-diagnostics.md`
*   *Status*: shipped — diagnostics now expose semantic-memory record counts grouped by source kind, so operators can verify source coverage without inspecting storage directly.

### 6.13 Conflict Summary Diagnostics **[BASELINE SHIPPED]**
*   *Ticket*: `052-conflict-summary-diagnostics.md`
*   *Status*: shipped — diagnostics now expose active conflict-case counts grouped by kind, status, integration family, and provider without leaking local or upstream conflict payloads.

### 6.14 System Diagnostics Surface **[BASELINE SHIPPED]**
*   *Ticket*: `053-system-diagnostics-surface.md`
*   *Status*: shipped — the web System surface now reads diagnostics directly and shows compact sync, worker, semantic source, and active conflict counts in the top stats.

### 6.15 Recall Context Message And Artifact Filter **[BASELINE SHIPPED]**
*   *Ticket*: `054-recall-context-message-artifact-filter.md`
*   *Status*: shipped — assistant recall-context queries now include the Phase 6 message and artifact semantic source kinds alongside captures and existing entity records.

### 6.16 Recall Focus Message And Artifact Provenance **[BASELINE SHIPPED]**
*   *Ticket*: `055-recall-focus-message-artifact-provenance.md`
*   *Status*: shipped — assistant focus lines now prefer durable message and artifact provenance IDs for recalled message/artifact hits before falling back to generic source IDs.

### 6.17 Semantic Contract Fixture Alignment **[BASELINE SHIPPED]**
*   *Ticket*: `056-semantic-contract-fixture-alignment.md`
*   *Status*: shipped — Phase 6 semantic contract docs and checked-in fixtures now reflect the shipped capture, message, and artifact semantic-record shapes.

### 6.18 System Semantic Source Breakdown **[BASELINE SHIPPED]**
*   *Ticket*: `057-system-semantic-source-breakdown.md`
*   *Status*: shipped — the web System surface now shows a compact semantic source-kind breakdown under the Recall Records diagnostic stat.

### 6.19 Phase 6 Ticket Index Alignment **[BASELINE SHIPPED]**
*   *Ticket*: `058-phase-6-ticket-index-alignment.md`
*   *Status*: shipped — the top-level ticket index now reflects the shipped Phase 6 packet through ticket 058 instead of only the original planned 040/041 entries.

### 6.20 Semantic Source Doctor Check **[BASELINE SHIPPED]**
*   *Ticket*: `059-semantic-source-doctor-check.md`
*   *Status*: shipped — `vel doctor` now reports semantic-memory source-kind counts using the existing read-only storage grouping.

### 6.21 Provider Secret Store Boundary **[BASELINE SHIPPED]**
*   *Ticket*: `066-provider-secret-store-boundary.md`
*   *Status*: shipped — provider credentials now persist through a local `secret_settings` boundary, and generic settings reads no longer return Todoist, Google Calendar, or OpenAI API secret records.

### 6.22 Now Command Service Transaction **[BASELINE SHIPPED]**
*   *Ticket*: `067-now-command-service-transaction.md`
*   *Status*: shipped — Now task lane, due-date, and reschedule routes now delegate to service commands; required commitment/current-context writes use a storage transaction boundary.

### 6.23 Runtime Public Route Inventory **[BASELINE SHIPPED]**
*   *Ticket*: `068-runtime-public-route-inventory.md`
*   *Status*: shipped — runtime API documentation now lists the full live public route inventory, and a route-group unit test guards the documented list against silent drift.

### 6.24 Client Sync Action Write Integrity **[BASELINE SHIPPED]**
*   *Ticket*: `069-client-sync-action-write-integrity.md`
*   *Status*: shipped — client sync actions now reject when required nudge lifecycle, related commitment, or capture-created signal writes fail.

### 6.25 Storage JSON Corruption Surfacing **[BASELINE SHIPPED]**
*   *Ticket*: `070-storage-json-corruption-surfacing.md`
*   *Status*: shipped — commitment, signal, nudge, assistant transcript, setting, artifact, and inferred-state JSON read failures now surface as `StorageError::DataCorrupted`; adjacent write-side serialization fallbacks no longer silently write `{}`.

### 6.26 Storage Error Boundary Classification **[BASELINE SHIPPED]**
*   *Ticket*: `071-storage-error-boundary-classification.md`
*   *Status*: shipped — `veld` now maps storage validation to `validation_error`, not-found to `not_found`, durable corruption and invalid persisted timestamps to `data_corrupted`, and database/migration failures to `internal_error`; duplicate service-local mappings were collapsed where no extra context was needed.

---

## Phase 7: Hybrid Duplex Voice Runtime
**Current Status: [IN PROGRESS / APPLE BRIDGE TICKET SHAPING]**

Phase 7 reopens the deferred duplex voice line ahead of broad WASM sandbox work. It owns the local-first voice/call runtime path while preserving the hybrid ownership split: native Apple shells own audio session policy and permissions, while the portable Rust core owns speech-engine state, buffering, turn orchestration, cancellation, and conversation policy. iOS on-device speech and watch voice functionality are in scope for the phase; watch may initially proxy capture/playback and control events through the paired phone rather than running the full duplex engine locally. The archived `v0.5.7` packet and `docs/future/hybrid-duplex-voice-runtime-spec.md` are source material, not proof of shipped behavior.

### 7.1 Duplex Architecture Reconfirmation **[BASELINE SHIPPED]**
*   *Ticket*: `045-duplex-architecture-reconfirmation.md`
*   *Status*: shipped — current Apple/Rust ownership, first Rust speech-engine files, fake-audio proving adapter target, and iOS/watch closeout proof gates are locked before implementation resumes.

### 7.2 Rust Speech Engine Spine **[BASELINE SHIPPED]**
*   *Ticket*: `046-rust-speech-engine-spine.md`
*   *Status*: shipped — `vel-core` now owns portable speech/duplex state and `veld` has a fake-audio service wrapper for proof seams, without moving native Apple session policy into Rust.

### 7.3 Proving Adapter And Duplex Loop **[BASELINE SHIPPED]**
*   *Ticket*: `047-proving-adapter-duplex-loop.md`
*   *Status*: shipped — a `veld` fake-audio harness now drives the portable speech engine through duplex turn, barge-in, cancellation, recovery, and terminal paths before iOS/watch bridge closeout claims.

### 7.4 iOS Duplex Bridge Real-Device Proof **[IN PROGRESS]**
*   *Ticket*: `048-ios-duplex-bridge-device-proof.md`
*   *Status*: in progress — backend and `VelAPI` now expose an authenticated typed event-batch seam for shared duplex semantics, VeliOS emits bounded lifecycle events into that seam, and the iOS simulator app target builds; physical iPhone evidence remains before closeout.

### 7.5 Watch Duplex Proxy Companion Proof **[IN PROGRESS]**
*   *Ticket*: `049-watch-duplex-proxy-companion-proof.md`
*   *Status*: in progress — VelWatch now emits bounded watch-proxy lifecycle events into the shared duplex event seam through `VelAPI`, and the watch simulator app target builds; paired-device or physical watch evidence remains before closeout.

### 7.6 Phone Companion Node Enrollment **[IN PROGRESS]**
*   *Ticket*: `050-phone-companion-node-enrollment.md`
*   *Status*: implemented pending manual revoke/repair proof — phone-owned companion identity, scoped companion enrollment, companion read bootstrap, and physical iPhone pairing/refresh evidence are recorded; backend revoke/repair now has an automated fail-closed proof, while live iPhone UI revoke/repair evidence remains before closeout.

---

## Phase 8: Supervised External Runtime And SDK Closure
**Current Status: [IN PROGRESS / CONTRACT BASELINE SHIPPED]**

Phase 8 owns the delegated-runtime follow-through from re-scoped connect and SDK work. It must remain supervised, capability-mediated, traceable, and local-first by default. Hosted/cloud control-plane work remains future-only unless a separate local-first boundary decision schedules it. Direct WASM sandbox runtime embedding remains delayed behind the duplex voice line and should not be treated as the next implementation priority. The host ABI contract itself is now locked so future runtime work can wire wasmtime without widening host authority.

Longer-term direction: Vel should be able to integrate with Idvisor as its supervised agent surface, likely through an embedded Zellij workspace presented in a browser surface. Idvisor remains a standalone system of record for that agent workspace; Vel may integrate with selected Idvisor crates, protocols, or surfaces when contracts are explicit, but Idvisor must not depend on Vel.

### 8.1 Connect Activation Contract **[BASELINE SHIPPED]**
*   *Ticket*: `050-connect-activation-contract.md`
*   *Status*: baseline shipped — live operator-authenticated `/v1/connect/instances` routes cover launch, list, inspect, attach, event replay/streaming, stdin, heartbeat, lease expiry, and termination; broad `/v1/connect` and `/v1/connect/worker` reservations remain fail-closed, while SDK fixture expansion continues in `052`.

### 8.2 WASM Host ABI Contract **[BASELINE SHIPPED]**
*   *Ticket*: `051-wasm-host-abi-contract.md`
*   *Status*: baseline shipped — `sandbox_abi/v1` now defines the Component Model host world, JSON envelope mapping, allowed host calls, capability mediation, evidence records, and resource-limit shape including host-call budget; direct wasmtime runtime embedding remains future work behind Phase 7 duplex voice.

### 8.3 External SDK Protocol Fixtures **[BASELINE SHIPPED]**
*   *Ticket*: `052-external-sdk-protocol-fixtures.md`
*   *Status*: baseline shipped — checked-in external SDK protocol fixtures cover launch, heartbeat, capability request, action request, capability denial, terminal state, protocol error, unknown major rejection, unknown message type rejection, and missing-field rejection before any broader SDK or transport expansion.
