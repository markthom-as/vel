# 041 - iOS Inline Composer Voice And Duplex Double Tap

Status: completed

## Context

The iOS composer microphone opened the full Voice sheet for normal recording. That made quick dictation feel like a modal workflow instead of matching the desktop composer behavior, where voice capture stays inline, visibly records, and transcribes into the active entry field.

Duplex voice still needs a reachable entry point, but it should be intentional and separate from quick dictation.

## Scope

1. Make a single tap on the composer microphone start or stop inline voice capture.
2. Keep voice recording visually indicated in the composer without opening a window.
3. Stream recognized transcript into the composer text field while preserving any typed prefix.
4. Make double tap on the microphone open the duplex voice surface.
5. Keep microphone and related composer icons orange.

## Implementation Notes

- `FloatingComposerDock` now observes `VoiceCaptureModel` and `VelClientStore` directly for the dock-level mic interaction.
- Single tap toggles the existing `VoiceCaptureModel` recorder and syncs transcript text into the composer.
- Double tap opens the existing voice sheet, now titled `Duplex Voice`, without changing the normal quick dictation path.
- The mic button switches to a stop icon and shows a compact orange recording status while recording.

## Verification

- `git diff --check -- clients/apple/Apps/VeliOS/ContentView.swift docs/tickets/apple/041-ios-inline-composer-voice-and-duplex-double-tap.md`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' -derivedDataPath /tmp/vel-ios-derived-inline-voice build -quiet`
