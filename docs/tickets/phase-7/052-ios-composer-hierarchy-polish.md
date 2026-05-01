# Ticket 052: iOS Composer Hierarchy Polish

## Owner
- Codex

## Status
- Complete

## Context
Ticket 051 moved the iPhone composer controls into one bottom bar and removed the vertical floating route stack. The resulting composer is structurally better, but the route icons still compete with the input field and the outer orange outline keeps the control feeling more like a custom HUD than an iOS surface.

## Goals
- Make the composer visually quieter while retaining Vel's dark mode and orange active-state identity.
- Give the text input more room so the placeholder and typed text do not feel squeezed.
- Keep surface switching available from the composer without showing three competing route buttons in the main row.

## Non-goals
- Backend, routing, capture, voice, or surface contract changes.
- Broader Now task-card styling changes.
- iPad, watchOS, macOS, or web changes.

## Acceptance Criteria
- The bottom composer uses a quieter border and material treatment.
- The surface selector is compact enough that the input remains the dominant element.
- Secondary controls remain neutral by default; orange remains reserved for active/primary states.
- `make apple-build` succeeds.
- The app launches on the iPhone 17 Pro Max simulator.
