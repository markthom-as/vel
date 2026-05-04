-- Local secret settings store for provider credentials.

CREATE TABLE IF NOT EXISTS secret_settings (
  key TEXT PRIMARY KEY,
  value_json TEXT NOT NULL
);

INSERT OR REPLACE INTO secret_settings (key, value_json)
SELECT key, value_json
FROM settings
WHERE key IN (
  'integration_todoist_secrets',
  'integration_google_calendar_secrets'
)
OR key LIKE 'llm_openai_api_secret_%';

DELETE FROM settings
WHERE key IN (
  'integration_todoist_secrets',
  'integration_google_calendar_secrets'
)
OR key LIKE 'llm_openai_api_secret_%';
