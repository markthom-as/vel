# Google Calendar Integration

This guide covers the current shipped native OAuth-backed Google Calendar path.

## What is implemented now

Google Calendar is handled through the web Settings integrations surface with:

- native browser OAuth with PKCE,
- local callback handling on the daemon `base_url`,
- `Sync now`,
- `Disconnect`,
- sync history and guidance,
- calendar selection controls.

For shipped-truth authority, see [MASTER_PLAN.md](../../MASTER_PLAN.md).

## Setup flow

Configure a Google Calendar native OAuth client ID for the daemon:

```toml
google_calendar_oauth_client_id = "000000000000-example.apps.googleusercontent.com"
```

You can also provide it with `VEL_GOOGLE_CALENDAR_OAUTH_CLIENT_ID`.

Do not put Google client secrets in `vel.toml`. If the specific Google desktop
OAuth client requires its downloaded `client_secret` during token exchange, store
that value only in Vel's local secret settings record.

In the web Settings `Integrations` tab:

1. Click `Connect Google`.
2. Complete the OAuth flow in the browser.
3. Return to Vel after the local callback page confirms the connection.
4. Click `Sync now`.

When connected, the integration card shows status and last sync metadata.

## Calendar selection behavior

Current behavior in Settings:

- `Sync all calendars by default` is enabled by default.
- If you disable that toggle, you can choose individual calendars.
- Unchecked calendars are excluded from Vel context and `Now` schedule data by default.
- If no calendars are checked, `Now` surfaces Calendar as `Unchecked` instead of treating it as live schedule input.
- If no calendars are loaded yet, Settings will tell you to connect Google and run sync.

This is a sync-scoping control, not a separate integration mode.

## What "working" looks like

Usually healthy state means:

- integration badge is connected,
- `last_sync_status` is successful,
- `last_sync_at` updates after sync,
- `last_item_count` is non-zero when events exist,
- calendar-derived schedule data appears in `Now` and context surfaces.

## Troubleshooting

If Google Calendar is stale, disconnected, or failing:

1. check guidance and status in Settings
2. retry `Sync now`
3. reconnect if disconnected
4. rerun evaluate if context still looks stale

CLI check path:

```bash
cargo run -p vel-cli -- sync calendar
cargo run -p vel-cli -- evaluate
```

## Data handling notes

Sensitive Google fields are stored in dedicated local secret settings records instead of public integration payloads.

Operationally:

- the OAuth client ID can live in config or the environment,
- Google desktop client secrets, when required by Google's token endpoint, stay in the local secret settings record,
- the transient PKCE verifier and issued OAuth tokens stay in the same local secret settings record,
- treat the local machine and database as sensitive,
- use Settings status/history to verify connection state,
- do not assume connected means fresh without checking last sync status/time.
