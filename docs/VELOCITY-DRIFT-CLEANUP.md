# Velocity Drift & Cleanup Audit

**Status date:** 2026-04-28
**Scope:** Full Rust workspace — all crates in `crates/*`, migrations, and Cargo workspace config.
**Overall verdict:** Architecture is sound; file-level organization and some design choices accumulated drift during rapid development. No correctness issues. All findings are cleanup/polish, not bugs.

---

## Summary Scorecard

| Dimension | Score | Notes |
|-----------|-------|-------|
| Layering correctness | 9/10 | Excellent. No coupling violations found. |
| Dead code | 6/10 | Crate-level `#![allow(dead_code)]` masks 228+ warning sites |
| Over-engineering | 6/10 | Two traits with a single implementation each |
| File organization | 8/10 | Phase 109 split route assembly, `Now` service helpers, tests, and DTO ownership into focused modules while preserving public entrypoints |
| Error handling consistency | 6/10 | Three different error patterns across layers |
| Dependency hygiene | 8/10 | Phase 107 completed the direct `chrono` / `chrono-tz` cleanup; timezone support now uses pinned `time-tz` |
| Schema ownership clarity | 8/10 | Phase 107 recheck found one active backup table and two planned foundation tables, not drop-safe orphaned schema |
| Config field usage | 9/10 | All fields read. No dead config. |

---

## Ticket Index

| ID | Title | Severity | Effort | Risk |
|----|-------|----------|--------|------|
| VD-01 | Remove single-impl `CapabilityResolver` trait | MEDIUM | 1h | LOW |
| VD-02 | Remove single-impl `ToolRunner` trait | MEDIUM | 1h | LOW |
| VD-03 | Delete dead policy structs in `policy_config.rs` | LOW | 30m | LOW |
| VD-04 | Lift crate-level `#![allow(dead_code)]` suppressions | HIGH | 2–4h | LOW |
| VD-05 | Complete chrono → time migration | MEDIUM | 6h | MEDIUM |
| VD-06 | Reclassify flagged schema tables (`vel_self_metrics`, `storage_targets`, `verification_records`) | MEDIUM | 3h | LOW |
| VD-07 | Split `app.rs` route registration (12,842 lines) | LOW | 4h | NONE |
| VD-08 | Split `now.rs` service (4,240 lines) | LOW | 8h | NONE |
| VD-09 | Reorganize `vel-api-types/src/lib.rs` (8,485 lines) | LOW | 6h | NONE |
| VD-10 | Standardize error handling across layers | MEDIUM | 8h | MEDIUM |
| VD-11 | Decide fate of `vel-sim` and `vel-agent-sdk` crates | LOW | 1h | NONE |

## Current Cleanup Status

The post-v0.5.7 cleanup follow-through is complete as of 2026-04-28.

| ID | Current status |
|----|----------------|
| VD-01 | Complete in Phase 106. `CapabilityResolver` fake polymorphism was removed before the final cleanup pass. |
| VD-02 | Complete in Phase 106. `ToolRunner` fake polymorphism was removed before the final cleanup pass. |
| VD-03 | Complete in Phase 106. Dead policy structs/accessors were removed while active policy surfaces were preserved. |
| VD-04 | Complete for the touched cleanup scope. Remaining intentional dead-code allowances are narrow and documented. |
| VD-05 | Complete in Phase 107. Active `veld` service/test seams use the `time` stack and direct workspace `chrono` / `chrono-tz` dependency overlap was removed. |
| VD-06 | Complete in Phase 107. Flagged schema was reclassified instead of deleted speculatively. |
| VD-07 | Complete in Phase 109. `app.rs` is now a small assembly root with route groups and tests split out. |
| VD-08 | Complete in Phase 109. `services/now.rs` is now an orchestration root with helpers split into `builders`, `calendar`, `freshness`, `labels`, `output`, `tasks`, `trust`, and `tests`. |
| VD-09 | Complete in Phase 109. `vel-api-types/src/lib.rs` is now a compact re-export index over grouped DTO modules. |
| VD-10 | Complete for the Phase 108 proof slice. Broader seam-by-seam rollout remains a future error-boundary normalization improvement, not unfinished Phase 108 scope. |
| VD-11 | Complete in Phase 108. `vel-sim` and `vel-agent-sdk` remain retained, documented, and discoverable through existing eval/execution workflows. |

---

## VD-01 — Remove single-impl `CapabilityResolver` trait

**File:** `crates/veld/src/services/capability_resolver.rs`
**Severity:** MEDIUM — unnecessary indirection, confuses the "is this swappable?" question
**Effort:** ~1 hour
**Risk:** LOW — stateless, no mocking, no test doubles

### Finding

The `CapabilityResolver` trait has exactly one implementation and is always called via `DefaultCapabilityResolver.resolve(...)` — never via a dynamic or generic dispatch path.

```rust
// capability_resolver.rs:6–13
pub trait CapabilityResolver {
    fn resolve(&self, request: &CapabilityResolutionRequest) -> CapabilityResolutionDecision;
}

pub struct DefaultCapabilityResolver;

impl CapabilityResolver for DefaultCapabilityResolver { ... }
```

**All call sites** (in `command_lang.rs`) construct the concrete type directly:

```rust
// command_lang.rs:20
use crate::services::capability_resolver::{CapabilityResolver, DefaultCapabilityResolver};

// command_lang.rs:497
let decision = DefaultCapabilityResolver.resolve(&CapabilityResolutionRequest { ... });

// command_lang.rs:615
let policy_decision = DefaultCapabilityResolver.resolve(&CapabilityResolutionRequest { ... });
```

`DefaultCapabilityResolver` is a unit struct (`struct DefaultCapabilityResolver;`) — it carries no state.

### Fix

Delete the trait. Convert to a module-level free function:

```rust
// capability_resolver.rs — after
pub fn resolve(request: &CapabilityResolutionRequest) -> CapabilityResolutionDecision {
    // same body from impl block
}
```

Update two call sites in `command_lang.rs:497` and `command_lang.rs:615` to call `capability_resolver::resolve(...)`.

Delete the now-unused import `use crate::services::capability_resolver::{CapabilityResolver, DefaultCapabilityResolver}` and replace with `use crate::services::capability_resolver::resolve as resolve_capability`.

---

## VD-02 — Remove single-impl `ToolRunner` trait

**File:** `crates/veld/src/services/tool_runner.rs`
**Severity:** MEDIUM — same pattern as VD-01
**Effort:** ~1 hour
**Risk:** LOW

### Finding

```rust
// tool_runner.rs:6–26
pub trait ToolRunner {
    async fn run(&self, request: &ToolInvocationRequest) -> ToolInvocationOutcome;
}

pub struct ShellToolRunner;

impl ToolRunner for ShellToolRunner {
    async fn run(&self, request: &ToolInvocationRequest) -> ToolInvocationOutcome { ... }
}
```

Only one call site in the workspace:

```rust
// command_lang.rs:24
use crate::services::tool_runner::{ShellToolRunner, ToolRunner};

// command_lang.rs:728
let tool_outcome = ShellToolRunner.run(&tool_request).await;
```

`ShellToolRunner` is a unit struct with no state.

### Fix

Delete the trait. Convert to a free async function:

```rust
// tool_runner.rs — after
pub async fn run_tool(request: &ToolInvocationRequest) -> ToolInvocationOutcome {
    // same body
}
```

Update `command_lang.rs:728` to call `tool_runner::run_tool(&tool_request).await`.

---

## VD-03 — Delete dead policy structs in `policy_config.rs`

**File:** `crates/veld/src/policy_config.rs`
**Severity:** LOW — misleads readers into thinking these policies are active
**Effort:** 30 minutes
**Risk:** LOW — zero callers outside the file itself

### Finding

Two policy-map structs are dead in the runtime policy config: `PolicyMedsNotLogged` and `PolicyMorningDrift`. Their accessor methods are also dead; runtime behavior for those nudge families is driven by context/nudge strings and `SuggestionPolicies::morning_drift`, not by `policies.*` typed accessors.

`PolicyMeetingPrepWindow` is active and must stay: `crates/veld/src/services/suggestions.rs` reads `meeting_prep_window().default_prep_minutes` when producing prep-time suggestions. `PolicyCommuteLeaveTime` is also active through `nudge_engine.rs` and `suggestions.rs`.

```rust
pub struct PolicyMedsNotLogged { /* no active typed accessor consumers */ }
pub struct PolicyMorningDrift { /* superseded by SuggestionPolicies::morning_drift */ }
```

The parent `PoliciesMap` holds `Option<PolicyMedsNotLogged>` and `Option<PolicyMorningDrift>` as fields only for config parsing/defaults. Those fields are safe to remove together with the matching config/schema entries.

### Fix

1. Delete `PolicyMedsNotLogged` and `PolicyMorningDrift` and their `impl Default` blocks.
2. Delete the two corresponding `Option<…>` fields from `PoliciesMap`.
3. Delete the two accessor methods.
4. Remove the two defaults from the `PoliciesMap::default()` factory.
5. Remove the inactive `policies.meds_not_logged` and `policies.morning_drift` keys from checked-in policy config/template/example/schema files.

---

## VD-04 — Lift crate-level `#![allow(dead_code)]` suppressions

**Files:**
- `crates/veld/src/lib.rs:1`
- `crates/veld/src/main.rs:1`
- `crates/vel-cli/src/client.rs:1`

**Severity:** HIGH — these blanket suppressions hide 228+ warning sites across 42 files. See `docs/DEAD-CODE.md` for the pre-suppression snapshot.
**Effort:** 2–4 hours per crate (depends on how many sites need `#[allow]` or deletion)
**Risk:** LOW — warnings are not errors; lifting the blanket is safe

### Finding

```rust
// crates/veld/src/lib.rs:1
#![allow(dead_code)]

// crates/veld/src/main.rs:1
#![allow(dead_code)]

// crates/vel-cli/src/client.rs:1
#![allow(dead_code)]
```

`DEAD-CODE.md` documents the clusters (see that file for per-file counts). Top contributors before suppression:

| File | Warning Sites |
|------|--------------|
| `services/writeback.rs` | 25 |
| `services/integrations_github.rs` | 22 |
| `services/integrations_email.rs` | 16 |
| `services/workflow_runner.rs` | 15 |
| `routes/integrations.rs` | 13 |
| `adapters/notes.rs` | 10 |

These are not random dead code — they are **implemented-but-not-yet-routed** surfaces (writeback, email, GitHub integrations). The blanket suppression was applied to make the build quiet during active development.

### Fix

Work through each cluster in priority order:

1. **Route the surface** if it's ready (writeback, GitHub) — this is the preferred fix.
2. **Apply a targeted `#[allow(dead_code)]`** on the specific item if it's intentionally future work, with a comment explaining why.
3. **Delete the item** if it's genuinely abandoned.

After triaging all 42 files, remove the three crate-level suppression attributes.

Do this work in a single focused session per crate — it's mechanical but must be done as a batch to avoid re-accumulating the blanket.

---

## VD-05 — Complete chrono → time migration

**Affected files:**
- `crates/veld/src/services/planning_profile.rs`
- `crates/veld/src/services/timezone.rs`
- `crates/veld/src/services/now.rs`
- `crates/veld/src/services/availability_projection.rs`
- `crates/veld/src/services/recurrence_materialization.rs`
- `crates/veld/tests/phase64_recurrence_and_availability.rs`
- `crates/veld/tests/phase62_recurrence_and_attendees.rs`
- `crates/veld/tests/phase62_availability.rs`
- `crates/veld/tests/phase64_gcal_black_box.rs`

**Workspace Cargo.toml:**
- `time` as the primary datetime crate
- `time-tz = { version = "3.0.0-rc.5.0.0", features = ["db_impl"] }` for IANA timezone conversion

**Severity:** MEDIUM — two temporal libraries in one binary, chrono is heavier and offset-naive by default
**Effort:** ~6 hours
**Risk:** MEDIUM — temporal logic is fragile; datetime arithmetic and timezone handling need careful migration

### Finding

The codebase started on `chrono`, migrated vel-core and vel-api-types to `time`, but left 5 service files and 4 test files still using `chrono`. Phase 107 completed the active `veld` service/test migration and removed direct workspace dependencies on `chrono` and `chrono-tz`.

```toml
# Cargo.toml
time = { version = "0.3", features = ["formatting", "macros", "parsing", "serde"] }
time-tz = { version = "3.0.0-rc.5.0.0", features = ["db_impl"] }
```

### Migration map

| chrono type | time equivalent |
|-------------|----------------|
| `chrono::DateTime<Utc>` | `time::OffsetDateTime` |
| `chrono::NaiveDate` | `time::Date` |
| `chrono::NaiveTime` | `time::Time` |
| `chrono::Duration` | `time::Duration` |
| `chrono_tz::Tz` | `time_tz::Tz` / `time_tz::TimeZone` |
| `Utc::now()` | `OffsetDateTime::now_utc()` |
| `.timestamp()` | `.unix_timestamp()` |
| `.format(...)` | `.format(&format_description!(...))` |

### Completed fix

1. Migrated `timezone.rs`, `now.rs`, `planning_profile.rs`, `availability_projection.rs`, `recurrence_materialization.rs`, and targeted tests to `time`.
2. Added `time-tz = { version = "3.0.0-rc.5.0.0", features = ["db_impl"] }` for IANA timezone operations.
3. Removed direct `chrono` and `chrono-tz` workspace dependencies.
4. Preserved timezone semantics: exact IANA timezone parsing, earliest instant for ambiguous local times, and explicit errors for undefined local times.

---

## VD-06 — Reclassify flagged schema tables

**Migration files:**
- `migrations/0020_vel_self_metrics.sql` — creates `vel_self_metrics`
- `migrations/0033_storage_backup_foundation.sql` — creates `storage_targets` and `verification_records`

**Severity:** MEDIUM — stale audit language made active/planned schema look disposable
**Effort:** 30 min to verify + documentation cleanup
**Risk:** LOW — no schema migration is required

### Finding

Phase 107 re-verification found the original orphaned-table claim was too broad. `storage_targets` is active in the backup repositories and later backup job schema. `verification_records` and `vel_self_metrics` do not currently have Rust repositories, but they are planned foundation schema for backup verification/trust and self-awareness/reflective tuning respectively. They are not safe to drop under the Phase 107 ownership gate.

| Table | Created in | Classification | Decision |
|-------|------------|----------------|----------|
| `storage_targets` | `0033_storage_backup_foundation.sql` | Active backup foundation | Keep; runtime backup repositories and `v0_backup_jobs` depend on it |
| `verification_records` | `0033_storage_backup_foundation.sql` | Planned backup verification/trust foundation | Keep; no active repository yet, but aligned with backup integrity and restore-planning direction |
| `vel_self_metrics` | `0020_vel_self_metrics.sql` | Planned self-awareness / reflective-tuning substrate | Keep; no active repository yet, but aligned with self-awareness contracts and nudge effectiveness tracking |

Tables that were initially suspected but are **actually in use** (false positives):
- `event_log` — used in `vel-storage/src/repositories/chat_repo.rs:479–519`
- `interventions` — used in `chat_repo.rs:282–447`
- `planning_constraints` — used in `planning_profiles_repo.rs:32–258`
- `routine_blocks` — Rust field name only, not a table name; lives in `planning_profile` JSON column
- `vel_sim` — used by `veld-evals` crate

### Fix

1. Keep all three tables.
2. Treat `storage_targets` as active backup infrastructure when touching backup or restore code.
3. Treat `verification_records` and `vel_self_metrics` as planned foundation schema. Before adding new tables in those areas, either use these contracts or update their owner docs.
4. Only create a future drop migration if a table fails both checks: no live-code use and no Master Plan or accepted architecture ownership.

---

## VD-07 — Split `app.rs` route registration

**File:** `crates/veld/src/app.rs` — **12,842 lines**
**Severity:** LOW — organizational; no correctness impact
**Effort:** ~4 hours
**Risk:** NONE — pure file split, no logic change

### Finding

`app.rs` is the daemon's assembly root and currently contains:
- 82 `pub mod` service module declarations (lines ~1–200)
- `public_routes()` function — ~60 lines
- `operator_authenticated_routes()` function — ~200 lines
- `worker_authenticated_routes()` function — ~80 lines
- Error handling glue (`AppError`, `IntoResponse` impls) — ~100 lines
- 1,000+ lines of integration test fixtures and `#[tokio::test]` functions

This means a search for route definitions requires scanning 12K lines. Test fixture changes intermingle with production code.

### Fix

Proposed split:

```
crates/veld/src/
  app.rs                    → keep: build_app(), AppState wiring, module declarations
  routes/mod.rs             → new: re-exports all route modules (already exists, expand)
  app/public_routes.rs      → new: move public_routes() fn here
  app/operator_routes.rs    → new: move operator_authenticated_routes() fn here
  app/worker_routes.rs      → new: move worker_authenticated_routes() fn here
  app/error.rs              → new: AppError, IntoResponse impls
  tests/integration/        → new: move all #[tokio::test] fixtures here
```

`app.rs` should reduce to ~200 lines after the split.

---

## VD-08 — Split `now.rs` service

**File:** `crates/veld/src/services/now.rs` — **4,240 lines**
**Severity:** LOW — organizational; the domain complexity is real, the file structure is not
**Effort:** ~8 hours
**Risk:** NONE — pure file split

### Finding

`now.rs` is the "Now surface" service — the most-used read path in the daemon. It currently houses:
- 36 output DTOs (structs for the Now response shape)
- 71+ functions across: data extraction, lane building, nudge generation, task prioritization, formatting
- Internal `#[cfg(test)]` unit tests

All correct code. The problem is navigability: finding the function that builds a specific lane requires knowing line numbers, and changing the task-lane logic risks accidentally touching nudge logic 200 lines away.

### Fix

```
crates/veld/src/services/now/
  mod.rs          → public API: re-exports, build_now_output() entry point
  output.rs       → all 36 DTO structs
  extractors.rs   → raw data extraction functions (reading from AppState, context)
  builders.rs     → build_* functions (header, status_row, task_lane, nudge_bars, etc.)
  composition.rs  → assembly logic (how builders are called and combined)
  reducers.rs     → signal reduction / priority sorting logic
```

Maintain identical public API — only the file layout changes. No rename of `pub` items.

---

## VD-09 — Reorganize `vel-api-types/src/lib.rs`

**File:** `crates/vel-api-types/src/lib.rs` — **8,485 lines, ~288 structs**
**Severity:** LOW — IDE intellisense and search performance
**Effort:** ~6 hours
**Risk:** NONE — pure file split, all items re-exported from `lib.rs`

### Finding

All 288 HTTP DTOs live in one file. The DTOs themselves are necessary — the API surface is genuinely large. The organizational problem is that finding `CommandPlanStepData` requires knowing it's somewhere in 8,485 lines, and IDE symbol lookup returns 288 candidates with no grouping.

### Fix

```
crates/vel-api-types/src/
  lib.rs           → re-exports only: pub use commands::*; pub use captures::*; etc.
  responses.rs     → ApiResponse<T>, ApiError, standard envelope types
  commands.rs      → Command* DTOs (~60 types)
  captures.rs      → Capture* DTOs (~20 types)
  projects.rs      → Project* DTOs (~20 types)
  commitments.rs   → Commitment* DTOs (~25 types)
  execution.rs     → Execution*, handoff, context DTOs (~30 types)
  chat.rs          → Chat*, message, intervention, thread DTOs (~30 types)
  sync.rs          → Sync, cluster, node DTOs (~20 types)
  integrations.rs  → Integration*, connection DTOs (~20 types)
  settings.rs      → Settings*, profile DTOs (~15 types)
```

`lib.rs` becomes a re-export index. All existing consumers continue to work (`use vel_api_types::CommandPlanRequest` stays valid).

---

## VD-10 — Standardize error handling across layers

**Affected:** all layers — routes, services, repos
**Severity:** MEDIUM — inconsistency forces per-call `.map_err()` boilerplate and makes error tracing harder
**Effort:** ~8 hours
**Risk:** MEDIUM — touches every error path; test carefully

### Finding

Three distinct error patterns coexist:

**Pattern A — Route layer** (`Result<impl IntoResponse, AppError>`):
```rust
// routes/captures.rs
pub async fn create_capture(...) -> Result<Json<ApiResponse<CaptureData>>, AppError>
```

**Pattern B — Service layer** (`Result<T, ServiceError>`):
```rust
// services/command_lang.rs
pub async fn plan_command(...) -> Result<CommandPlanOutput, ServiceError>
```

**Pattern C — Repository layer** (raw `sqlx::Error`):
```rust
// vel-storage/src/repositories/captures_repo.rs
pub async fn insert(...) -> Result<(), sqlx::Error>
```

This creates a conversion chain at every boundary: `sqlx::Error → StorageError → ServiceError → AppError`. Each conversion is bespoke.

### Fix

Define a single `VelError` in `vel-core` (or a new `vel-error` crate):

```rust
#[derive(Debug, thiserror::Error)]
pub enum VelError {
    #[error("not found: {0}")]
    NotFound(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("validation: {0}")]
    Validation(String),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("internal: {0}")]
    Internal(String),
}
```

Repositories return `Result<T, VelError>`. Services return `Result<T, VelError>`. Routes map `VelError → AppError` (HTTP codes) in one place via `impl From<VelError> for AppError`.

This removes the layered conversion chain and makes `?` propagation work cleanly through all three tiers.

---

## VD-11 — Decide fate of `vel-sim` and `vel-agent-sdk`

**Files:**
- `crates/vel-sim/` — 16KB simulation harness
- `crates/vel-agent-sdk/` — 16KB agent SDK wrapper

**Severity:** LOW — no correctness issue; just crate count and CI overhead
**Effort:** 1 hour (decision + action)
**Risk:** NONE

### vel-sim

`vel-sim` is used by `veld-evals` (`crates/veld-evals/Cargo.toml:19`, `crates/veld-evals/src/lib.rs:14`). It is a legitimate crate supporting the evaluation framework. **Status: KEEP.**

No action needed — the earlier concern about orphaning was a false alarm.

### vel-agent-sdk

`vel-agent-sdk` is retained. Phase 108 made it discoverable through the supervised execution/runtime lane and documented it as the reference external/runtime envelope client. Future SDK growth should stay behind the supervised execution boundary instead of bypassing review gates or adding a new top-level CLI family prematurely.

---

## What Is Warranted Complexity

For completeness, the following were reviewed and found to be **justified**:

| Item | Why it's fine |
|------|--------------|
| `vel-api-types` size (288 DTOs) | One DTO per endpoint field is correct; size = API surface |
| `services/now` logic depth | "Now" is still the most complex read in the system, but Phase 109 split orchestration, builders, calendar extraction, freshness, labels, outputs, tasks, trust, and tests into separate files |
| `services/command_lang.rs` (2,142 lines) | NL intent parsing + safety checks + execution planning — real domain |
| `services/client_sync.rs` (2,770 lines) | Distributed sync protocol + cluster discovery — real domain |
| 46 repositories | 50 tables → 46 repos is correctly scoped; no trivially thin repos |
| `LlmProvider` trait | 6 implementations — legitimate polymorphism |
| `SignalReducer` trait | 4 implementations — legitimate polymorphism |
| All 50 migrations | Every migration in use or recently dropped via `event_log`/`interventions` |
| Auth middleware pattern | Token-class enforcement is correct for multi-role API |

---

## Completed Execution Order

The cleanup was completed as post-v0.5.7 follow-through:

1. **Phase 106:** VD-01 through VD-04 cleanup around fake polymorphism, dead policy surfaces, and warning posture.
2. **Phase 107:** VD-05 and VD-06 temporal/schema cleanup.
3. **Phase 108:** VD-10 and VD-11 error-boundary proof plus simulation/SDK crate decisions.
4. **Phase 109:** VD-07 through VD-09 module and DTO reorganization, with the final Now service split completed on 2026-04-28.
