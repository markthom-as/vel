import type { IntegrationsData, LocalIntegrationData, SettingsData } from '../../types';
import { resolveProviderSemantic } from '../../core/Theme/semanticRegistry';
import { formatMaybeTimestamp } from './systemSupportPresentation';

type IntegrationProviderKey =
  | 'google_calendar'
  | 'todoist'
  | 'activity'
  | 'health'
  | 'git'
  | 'messaging'
  | 'reminders'
  | 'notes'
  | 'transcripts';

export type IntegrationProviderSummary = {
  key: IntegrationProviderKey;
  label: string;
  guidance: string;
  status: string;
  configured: boolean;
  connected?: boolean;
  lastSyncAt: number | null;
  meta: Array<{ label: string; value: string }>;
};

export type LlmRoutingProfileSummary = {
  id: string;
  provider: string;
  model: string;
  baseUrl: string;
  contextWindow: number | null;
  enabled: boolean;
  editable: boolean;
  hasApiKey: boolean;
  apiKeySource: string | null;
  isDefault: boolean;
  isFallback: boolean;
};

export function providerSummaries(integrations: IntegrationsData): IntegrationProviderSummary[] {
  const locals: Array<{ key: Exclude<IntegrationProviderKey, 'google_calendar' | 'todoist'>; data: LocalIntegrationData }> = [
    { key: 'activity', data: integrations.activity },
    { key: 'health', data: integrations.health },
    { key: 'git', data: integrations.git },
    { key: 'messaging', data: integrations.messaging },
    { key: 'reminders', data: integrations.reminders },
    { key: 'notes', data: integrations.notes },
    { key: 'transcripts', data: integrations.transcripts },
  ];

  return [
    {
      key: 'google_calendar',
      label: resolveProviderSemantic('google_calendar').label,
      guidance: integrations.google_calendar.guidance?.detail ?? integrations.google_calendar.last_error ?? 'Calendar connection is healthy.',
      status: integrations.google_calendar.connected ? 'connected' : integrations.google_calendar.configured ? 'configured' : 'not configured',
      configured: integrations.google_calendar.configured,
      connected: integrations.google_calendar.connected,
      lastSyncAt: integrations.google_calendar.last_sync_at,
      meta: [
        {
          label: 'Sync enabled',
          value: `${integrations.google_calendar.calendars.filter((calendar) => calendar.sync_enabled).length}`,
        },
        {
          label: 'Visible',
          value: `${integrations.google_calendar.calendars.filter((calendar) => calendar.display_enabled).length}`,
        },
        {
          label: 'Events synced',
          value: `${integrations.google_calendar.last_item_count ?? 0}`,
        },
        { label: 'Last sync', value: formatMaybeTimestamp(integrations.google_calendar.last_sync_at) },
      ],
    },
    {
      key: 'todoist',
      label: resolveProviderSemantic('todoist').label,
      guidance: integrations.todoist.guidance?.detail ?? integrations.todoist.last_error ?? 'Todoist connection is healthy.',
      status: integrations.todoist.connected ? 'connected' : integrations.todoist.configured ? 'configured' : 'not configured',
      configured: integrations.todoist.configured,
      connected: integrations.todoist.connected,
      lastSyncAt: integrations.todoist.last_sync_at,
      meta: [
        { label: 'Last item count', value: `${integrations.todoist.last_item_count ?? 0}` },
        { label: 'Last sync', value: formatMaybeTimestamp(integrations.todoist.last_sync_at) },
      ],
    },
    ...locals.map(({ key, data }) => ({
      key,
      label: resolveProviderSemantic(key).label,
      guidance: data.guidance?.detail ?? data.last_error ?? 'No additional guidance recorded.',
      status: data.configured ? 'configured' : 'not configured',
      configured: data.configured,
      lastSyncAt: data.last_sync_at,
      meta: [
        { label: 'Source', value: data.source_path ?? 'Unset' },
        { label: 'Last sync', value: formatMaybeTimestamp(data.last_sync_at) },
      ],
    })),
  ];
}

export function llmRoutingProfiles(settings: SettingsData | null | undefined): LlmRoutingProfileSummary[] {
  const llm = settings?.llm;
  if (!llm) {
    return [];
  }
  return llm.profiles.map((profile) => ({
    id: profile.id,
    provider: profile.provider,
    model: profile.model,
    baseUrl: profile.base_url,
    contextWindow: profile.context_window ?? null,
    enabled: profile.enabled,
    editable: profile.editable,
    hasApiKey: profile.has_api_key ?? false,
    apiKeySource: profile.api_key_source ?? null,
    isDefault: llm.default_chat_profile_id === profile.id,
    isFallback: llm.fallback_chat_profile_id === profile.id,
  }));
}
