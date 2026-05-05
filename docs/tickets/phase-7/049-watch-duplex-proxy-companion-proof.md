---
title: Watch Duplex Proxy Companion Proof
status: in_progress
owner: staff-eng
type: implementation
priority: high
created: 2026-04-28
depends_on:
  - 047-proving-adapter-duplex-loop
labels:
  - voice
  - watch
  - companion
  - phase-7
---

# Context & Objectives

Watch voice functionality is in Phase 7 scope, but the first acceptable implementation may proxy capture, playback, and control events through the paired iPhone. This ticket owns that bounded watch companion proof without inventing a watch-local engine or durable watch-only conversation state.

The goal is to prove that VelWatch can participate in the same duplex conversation semantics as iOS and the Rust speech engine, even when the watch acts as an edge control surface.

# Ownership

- `clients/apple/Apps/VelWatch/ContentView.swift`: owns watch capture/control UI, watch-local permission handling where available, haptics, and companion proof evidence.
- `clients/apple/Apps/VeliOS/ContentView.swift`: owns paired-phone proxy behavior only if watch events must relay through the phone for the first proof.
- `clients/apple/VelAPI/Sources/VelAPI/VelClient.swift`: owns Swift client helpers for any shared watch/iOS request path.
- `clients/apple/VelAPI/Tests/VelAPITests/WatchSignalTests.swift` and `WatchSurfaceActionTests.swift`: own focused Swift regression coverage for watch request packaging where applicable.
- `crates/vel-api-types/src/apple.rs`, `crates/veld/src/routes/apple.rs`, and `crates/veld/src/services/apple_voice.rs`: own backend DTO, thin route, and service changes only if the proxy path needs a stable backend contract.
- `crates/vel-core/src/speech.rs` and `crates/veld/src/services/speech_engine.rs`: own shared speech semantics only when the watch proxy exposes a missing portable event.

# Technical Requirements

- Preserve watch as an edge/companion surface, not a policy or planning authority.
- Reuse the same `SpeechClientEvent` semantics and conversation identity used by the iOS/backend bridge.
- Allow the first watch implementation to proxy through iPhone when watch-local speech recognition or playback is constrained.
- Keep unsupported watch follow-through explicit: hand off to iPhone or backend rather than silently forking behavior.
- Record limits of watch-local speech recognition, audio playback, route availability, and paired-phone dependency.
- Keep iOS real-device closeout separate unless both tickets are intentionally implemented together with disjoint proof evidence.

# Non-Goals

- No watch-local durable conversation store.
- No watch-local synthesis, planner, credential, or broad thread-management authority.
- No requirement that the watch host the full duplex engine locally.
- No hosted/cloud STT or TTS requirement.
- No WASM or external SDK work.

# Implementation Steps

1. Audit current VelWatch quick capture and voice code against the Phase 7 speech-event boundary. **Status: in progress; current VelWatch owns haptics, transcript display where supported, quick thread append, watch capture, overdue shortcut submission, and duplex control events. Physical-device proof found this build does not have watch-local `Speech` support, so unsupported local recognition now degrades to an explicit iPhone voice handoff request instead of a dead mic path.**
2. Choose the smallest proxy path: direct backend submission from watch, paired-phone relay, or a documented split if platform constraints require it. **Status: in progress; the first implementation uses direct backend submission through the existing shared `VelClient` because there is no accepted paired-phone relay seam yet.**
3. Add focused Swift tests for watch request packaging or proxy client helpers where practical. **Status: in progress; the shared `VelAPI` duplex event client helper is already covered by `AppleDuplexVoiceEventsTests`, and VelWatch reuses that helper rather than adding a watch-only wire shape.**
4. Add focused Rust tests only if the proxy path introduces backend DTO or service behavior.
5. Run a physical watch or accepted paired-device proof and record whether capture/control is watch-local, phone-proxied, or partially unsupported. **Status: partially proven as of 2026-05-04; physical-watch targeted build and direct install now succeed for Apple Watch `1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9`, and user observation confirmed the installed build reports local speech recognition unavailable. Watch-local STT is therefore unsupported for this build; the current proof path is watch-proxy control plus iPhone voice handoff. User/manual foreground launch plus iPhone-side voice observation remains required before closeout.**
6. Update this ticket with shipped status, exact verification commands, and remaining platform caveats.

# Acceptance Criteria

1. Watch voice/control participates in the shared duplex conversation semantics, at least through paired-phone proxy.
2. No watch-only engine or watch-only conversation truth is introduced.
3. Unsupported watch-local behavior is explicit and handed off instead of silently degraded.
4. Physical watch or accepted paired-device evidence is recorded before this ticket is marked complete.
5. iOS and watch closeout evidence remain distinguishable.

# Verification

- `cargo test -p veld speech_engine`
- `cargo test -p veld --test duplex_speech_engine`
- `swift test --package-path clients/apple/VelAPI` **(passing for the shared Swift client helper; does not compile the watch app target)**
- `xcodebuild -checkFirstLaunchStatus` **(passing after local Xcode setup was completed)**
- `make apple-build-watch-sim` **(passing for the watch simulator app target, including the deduplicated proxy transcript bridge; physical watch or accepted paired-device proof remains required before closeout)**
- `make apple-list-devices` **(passing; physical Apple Watch `1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9` is visible as available/paired)**
- `APPLE_DEVELOPMENT_TEAM=XSG3QYM364 make apple-build-watch-device` **(passing for the physical watchOS app target with device signing)**
- `APPLE_DEVELOPMENT_TEAM=XSG3QYM364 APPLE_WATCH_DEVICE_ID=1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9 make apple-install-watch-device` **(earlier install blocked after the successful device build because CoreDevice remote pairing rejected the connection request and reported `Ensure the device is paired with this machine`)**
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VelWatch -configuration Debug -destination 'id=1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9' -derivedDataPath var/apple-device-build/watch-physical -allowProvisioningUpdates -allowProvisioningDeviceRegistration DEVELOPMENT_TEAM=XSG3QYM364 PRODUCT_BUNDLE_IDENTIFIER=vel.VeliOS.watchkitapp INFOPLIST_KEY_WKCompanionAppBundleIdentifier=vel.VeliOS build` **(2026-05-04 succeeded for the physical watch destination and produced `var/apple-device-build/watch-physical/Build/Products/Debug-watchos/VelWatch.app`)**
- `APPLE_WATCH_DEVICE_ID=1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9 APPLE_WATCH_APP_PATH=/Users/jove/code/vel/var/apple-device-build/watch-physical/Build/Products/Debug-watchos/VelWatch.app bash scripts/apple-install-watch-device.sh` **(2026-05-04 succeeded; installed bundle `vel.VeliOS.watchkitapp` at `/private/var/containers/Bundle/Application/811655FC-522D-4981-915F-2C5E03D26610/VelWatch.app/`)**
- `APPLE_DEVELOPMENT_TEAM=XSG3QYM364 APPLE_WATCH_DEVICE_ID=1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9 make apple-install-watch-device` **(2026-05-04 post-tooling-fix retry selected `platform=watchOS,id=1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9`, `var/apple-device-build/watch-physical`, and `-allowProvisioningDeviceRegistration`, but was interrupted after stalling in `xcodebuild`; Xcode then reported `unexpected service error: The Xcode build system has crashed`. This command is not counted as passing.)**
- `xcrun devicectl device info apps --device 1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9` **(2026-05-04 showed installed app `Vel` with bundle identifier `vel.VeliOS.watchkitapp`)**
- `xcrun devicectl device info processes --device 1A76B2C5-C401-5828-AD85-A2CAFA8FFDA9` **(2026-05-04 showed no `VelWatch` process after install; manual foreground launch remains required before voice/control proof)**
- physical watch UI observation **(2026-05-04 reported `Speech recognition is unavailable for this watch build`; local watch STT is not counted as supported in this build)**
- watch fallback implementation **(2026-05-04 updated `VelWatch` so the voice control labels the unsupported path as `Phone voice handoff`, emits a `.startListening(surface: .watchProxy, ...)` duplex event, and queues a `watch_voice_handoff` capture for iPhone continuation)**
- `swift test --package-path clients/apple/VelAPI --filter AppleDuplexVoiceEventsTests` **(passing for the shared duplex event client helper)**
- `make apple-build-watch-sim` **(2026-05-04 interrupted after Xcode stalled in the WatchSimulator SDK `clang -dM` probe; not counted as passing for this fallback slice)**
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VelWatch -destination 'platform=watchOS Simulator,name=Apple Watch Series 11 (46mm)' -derivedDataPath /tmp/vel-watch-handoff-build build` **(2026-05-04 also stalled in the same SDK probe before Swift compilation; not counted as passing)**
- physical watch or accepted paired-device run, with evidence recorded in this ticket before closeout
- `git diff --check -- docs/tickets/phase-7/049-watch-duplex-proxy-companion-proof.md`
