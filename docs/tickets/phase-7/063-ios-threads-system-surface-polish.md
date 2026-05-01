# 063 - iOS Threads And System Surface Polish

## Status

Complete

## Problem

Threads and System currently expose the right backend-owned data, but the layouts still feel like implementation scaffolding. Threads is sparse and card-heavy for a high-density phone surface. System contains too much explanatory copy and does not scan like an Apple settings/control surface.

## Scope

- Refresh the iOS Threads surface hierarchy without changing backend contracts.
- Keep the bottom composer behavior intact: Now captures, Threads submits assistant entries, System captures system notes.
- Refresh the iOS System layout into a denser native settings/control surface.
- Keep orange reserved for selected or active states.
- Preserve high information density and existing route, pairing, integration, and runtime controls.

## Verification

- Build VeliOS for the iPhone Pro Max simulator.
- Run VeliOS on the iPhone Pro Max simulator.
- Inspect Threads and System visually enough to catch layout regressions.
