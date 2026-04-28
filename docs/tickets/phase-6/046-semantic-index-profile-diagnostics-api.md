---
title: Semantic Index Profile Diagnostics API
status: complete
owner: staff-eng
type: implementation
priority: medium
created: 2026-04-28
depends_on:
  - 045-semantic-index-profile-health
labels:
  - vel-api-types
  - veld
  - web
  - diagnostics
  - phase-6
---

# Context & Objectives

Ticket `045` added semantic index profile counts and a `vel doctor` warning for mixed embedding profiles. This ticket exposes the same read-only counts through the operator diagnostics API so browser/operator surfaces can inspect semantic index health without shelling out to doctor.

# Ownership

- `crates/vel-api-types/src/diagnostics.rs`: owns the wire DTO.
- `crates/veld/src/routes/diagnostics.rs`: maps storage profile counts into diagnostics output.
- `clients/web/src/types.ts`: decodes the diagnostics payload at the browser boundary.

# Technical Requirements

- Add a `semantic_index_profiles` diagnostics field.
- Include `embedding_model`, `embedding_revision`, and `record_count` per profile.
- Keep the field read-only and local-first.
- Do not introduce rebuild behavior, backend migration, hosted services, or UI policy.

# Acceptance Criteria

1. `/api/diagnostics` returns semantic index profile counts. **Status: complete.**
2. The web client decoder accepts and validates the new field. **Status: complete.**
3. Existing diagnostics callers remain compatible through an empty default when the field is absent. **Status: complete.**

# Verification

- `cargo test -p veld diagnostics_endpoint_includes_semantic_index_profiles`
- `cd clients/web && npx eslint src/types.ts`
- `git diff --check -- crates/vel-api-types/src/diagnostics.rs crates/veld/src/routes/diagnostics.rs clients/web/src/types.ts docs/tickets/phase-6/046-semantic-index-profile-diagnostics-api.md`
