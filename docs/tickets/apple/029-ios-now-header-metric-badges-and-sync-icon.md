---
title: iOS Now Header Metric Badges and Sync Icon
status: completed
owner: staff-eng
type: implementation
priority: high
created: 2026-04-30
depends_on:
  - 028-ios-now-floating-overview-and-calendar-summary.md
labels:
  - apple
  - ios
  - now
  - polish
---

# Context

The Now lane counters still lived in the overview content as larger labeled pills. The top header also used a wide text connection badge plus a separate spinner while syncing, which made the row heavier than intended.

# Requirements

1. Move Now lane badges into the top row with `Vel Now`, right-aligned after the title.
2. Render badges as icon plus number only.
3. Remove the duplicate labeled badge strip from the Now overview.
4. Replace the text live badge with an icon-only connected indicator in the same badge style.
5. Animate the connected indicator while syncing.

# Implementation Notes

- Added `SurfaceHeaderBadge` data and a compact `SurfaceHeaderBadgeView`.
- Passed Now-only header badges into the shared surface scaffold for iPhone and iPad shells.
- Reused the Now task lane data to compute active, next, inbox, backlog, and overdue counts.
- Removed `statusPillStrip` and `statusPill` from `TodayTab`.
- Replaced the text connection badge and separate progress spinner with a matching icon-only connection badge using a pulse symbol effect while syncing.

# Verification

- `git diff --check -- clients/apple/Apps/VeliOS docs/tickets/apple`
- `xcodebuild -project clients/apple/Vel.xcodeproj -scheme VeliOS -destination 'platform=iOS Simulator,name=iPhone 17 Pro Max' build -quiet`
- Simulator screenshot for the compact header badge row and icon-only sync state.
