# Phase 6 Ticket Pack: Local Memory, Sync, And Recall Expansion

This directory owns the local-first Phase 6 follow-through for re-scoped sync ordering and semantic-memory work.

## Scope

Phase 6 is allowed to shape and implement:

1. deterministic node identity and ordering primitives
2. bounded conflict policy and replay proof
3. semantic-memory contracts, indexing, and retrieval over local durable inputs
4. operator-readable diagnostics for sync and recall outcomes

Phase 6 must not introduce mandatory cloud dependencies, hosted control-plane assumptions, delegated-runtime launch behavior, or duplex voice implementation.

## Execution Order

### Wave 1: Contract And Primitive Lock

1. `040-sync-ordering-prerequisites.md` - complete
2. `041-semantic-memory-contract-lock.md` - complete

### Wave 2: First Proof Slices

1. `042-todoist-ordering-conflict-proof.md` - complete
2. `043-ordering-conflict-operator-evidence.md` - complete

### Future Waves

1. `044-semantic-recall-profile-diagnostics.md` - complete
2. `045-semantic-index-profile-health.md` - complete
3. `046-semantic-index-profile-diagnostics-api.md` - complete
4. `047-semantic-processing-job-health.md` - complete
5. `048-message-artifact-semantic-source-contract.md` - complete
6. `049-apple-reminders-writeback-boundary.md` - complete
7. `050-apple-reminders-operator-evidence.md` - complete
8. `051-semantic-source-kind-diagnostics.md` - complete
9. `052-conflict-summary-diagnostics.md` - complete
10. `053-system-diagnostics-surface.md` - complete
11. `054-recall-context-message-artifact-filter.md` - complete
12. `055-recall-focus-message-artifact-provenance.md` - complete
13. `056-semantic-contract-fixture-alignment.md` - complete
14. `057-system-semantic-source-breakdown.md` - complete
15. `058-phase-6-ticket-index-alignment.md` - complete
16. `059-semantic-source-doctor-check.md` - complete
17. `065-now-task-lane-local-completion.md` - complete
18. `066-provider-secret-store-boundary.md` - complete
19. `067-now-command-service-transaction.md` - complete
20. `068-runtime-public-route-inventory.md` - complete
21. `069-client-sync-action-write-integrity.md` - complete
22. `070-storage-json-corruption-surfacing.md` - complete
23. `071-storage-error-boundary-classification.md` - complete

Future tickets may add broader sync reconciliation, storage migrations, hybrid retrieval, and additional diagnostics after the current proof slices land.

## Release Gate

1. Ordering and semantic-memory contracts are explicit enough that implementation agents do not invent tie-breakers, embedding provenance, ranking rules, or source-object semantics.
2. Verification commands are listed on each ticket and remain local-first.
3. Any schema-bearing follow-on ticket includes owner docs, templates/examples where applicable, machine-readable schema/manifest changes where applicable, and parse/build verification.
