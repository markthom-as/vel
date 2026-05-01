---
title: Apple Build Warning Cleanup
status: completed
owner: codex
type: implementation-ticket
priority: medium
created: 2026-04-30
completed: 2026-04-30
labels:
  - apple
  - xcode
  - build
---

# Apple Build Warning Cleanup

## Objective

Keep the canonical Apple simulator build path warning-clean for the warning groups found by `make apple-build`.

## Scope

- Fix the `VoiceCaptureModel` speech synthesizer delegate actor-isolation warning emitted by Xcode.
- Disable app-intent const-value extraction on the non-AppIntents `VeliOS` app target while leaving the `VelIntentsExtension` target intact.
- Keep optional browser/WASM bridge scaffolding from emitting dead-code warnings during the native Apple embedded-bridge package step.
- Do not change Apple UI behavior, backend contracts, assets, or model routing configuration.

## Acceptance Criteria

- `make apple-build` succeeds.
- The build no longer emits the `AVSpeechSynthesizerDelegate` actor-isolation warning.
- The build no longer emits App Intents metadata extraction warnings for the `VeliOS` app target.
- The build no longer emits `vel-embedded-bridge` dead-code warnings for browser/WASM-only scaffold helpers during native Apple packaging.

## Verification

- `make apple-build`
