---
title: Cross-Platform Visible App Name
status: completed
owner: codex
type: implementation-ticket
priority: medium
created: 2026-04-30
completed: 2026-04-30
labels:
  - apple
  - web
  - naming
---

# Objective

Ensure user-visible app names read as `Vel` across supported Apple and web surfaces.

# Scope

- Normalize iOS, widget extension, and intents extension bundle display and bundle names to `Vel`.
- Normalize generated watchOS and macOS bundle name metadata to `Vel` while preserving build target and product identity.
- Normalize the web document and install title metadata to `Vel`.

# Acceptance Criteria

- Apple Info.plist display-name and bundle-name keys resolve to `Vel` for user-facing app surfaces.
- Web browser title and install title metadata read `Vel`.
- Build products and bundle identifiers are not renamed.

# Verification

- `plutil -lint clients/apple/Apps/VeliOS/Info.plist clients/apple/Apps/VelWidgetExtension/Info.plist clients/apple/Apps/VelIntentsExtension/Info.plist`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -configuration Debug -destination id=8C970E06-34C5-4C5D-A49F-2226B02ED281 build`
- `npm --prefix clients/web run build`
