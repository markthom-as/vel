import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { buildCoreSetupStatus, maybeBuildEmbeddedLinkingRequestDraft } from '../../data/operator';
import type { IntegrationsData, SettingsData } from '../../types';
import { Button } from '../../core/Button';
import { cn } from '../../core/cn';
import {
  SystemDocumentField,
  SystemDocumentItem,
  SystemDocumentList,
  SystemDocumentStatusChip,
  SystemDocumentToggleRow,
} from '../../core/SystemDocument';
import { resolveStateStatusSemantic } from '../../core/Theme/semanticRegistry';
import {
  SYSTEM_CORE_SETTING_ANCHORS,
  SYSTEM_TASKS_ANCHORS,
  systemChildAnchor,
  systemTargetForProvider,
  type SystemNavigationTarget,
} from './systemNavigation';

const CLIENT_LOCATION_LOOKUP_URL = 'https://nominatim.openstreetmap.org/reverse';

type ReverseGeocodeAddress = {
  city?: unknown;
  town?: unknown;
  village?: unknown;
  hamlet?: unknown;
  county?: unknown;
  state?: unknown;
  state_district?: unknown;
  country?: unknown;
};

type ReverseGeocodeResponse = {
  address?: ReverseGeocodeAddress;
  display_name?: unknown;
};

function expectLocationPart(value: unknown): string | null {
  return typeof value === 'string' && value.trim().length > 0 ? value.trim() : null;
}

function formatClientLocationLabel(response: ReverseGeocodeResponse): string | null {
  const city =
    expectLocationPart(response.address?.city)
    ?? expectLocationPart(response.address?.town)
    ?? expectLocationPart(response.address?.village)
    ?? expectLocationPart(response.address?.hamlet);
  const region =
    expectLocationPart(response.address?.state)
    ?? expectLocationPart(response.address?.state_district)
    ?? expectLocationPart(response.address?.county);
  const country = expectLocationPart(response.address?.country);

  if (city && region) {
    return `${city}, ${region}`;
  }
  if (city && country) {
    return `${city}, ${country}`;
  }
  if (region && country) {
    return `${region}, ${country}`;
  }

  const fallback = expectLocationPart(response.display_name);
  if (!fallback) {
    return null;
  }
  return fallback.split(',').slice(0, 2).join(', ').trim() || fallback;
}

function inferHostNodeDisplayName(): string | null {
  if (typeof window === 'undefined') {
    return null;
  }
  const hostname = window.location.hostname.trim();
  if (!hostname) {
    return null;
  }
  if (hostname === 'localhost' || hostname === '127.0.0.1' || hostname === '[::1]') {
    return 'Local node';
  }
  const normalized = hostname
    .split('.')[0]
    ?.replace(/[-_]+/g, ' ')
    .trim();
  if (!normalized) {
    return null;
  }
  return normalized.replace(/\b\w/g, (part) => part.toUpperCase());
}

function inferHostTimezone(): string | null {
  try {
    const timezone = Intl.DateTimeFormat().resolvedOptions().timeZone;
    return timezone?.trim() ? timezone.trim() : null;
  } catch {
    return null;
  }
}

function hasMeaningfulText(value: string | null | undefined): boolean {
  return typeof value === 'string' && value.trim().length > 0;
}

function getBrowserCoordinates(): Promise<{ latitude: number; longitude: number }> {
  if (typeof navigator === 'undefined' || !navigator.geolocation) {
    return Promise.reject(new Error('Browser geolocation is unavailable on this device.'));
  }

  return new Promise((resolve, reject) => {
    navigator.geolocation.getCurrentPosition(
      (position) => {
        resolve({
          latitude: position.coords.latitude,
          longitude: position.coords.longitude,
        });
      },
      (error) => {
        if (error.code === error.PERMISSION_DENIED) {
          reject(new Error('Location permission was denied.'));
          return;
        }
        if (error.code === error.POSITION_UNAVAILABLE) {
          reject(new Error('Browser geolocation could not determine a position.'));
          return;
        }
        if (error.code === error.TIMEOUT) {
          reject(new Error('Browser geolocation timed out.'));
          return;
        }
        reject(new Error('Browser geolocation failed.'));
      },
      {
        enableHighAccuracy: false,
        timeout: 10000,
        maximumAge: 300000,
      },
    );
  });
}

async function lookupClientLocationLabel(): Promise<string> {
  const { latitude, longitude } = await getBrowserCoordinates();
  const url = new URL(CLIENT_LOCATION_LOOKUP_URL);
  url.searchParams.set('format', 'jsonv2');
  url.searchParams.set('lat', latitude.toString());
  url.searchParams.set('lon', longitude.toString());
  url.searchParams.set('zoom', '10');
  url.searchParams.set('addressdetails', '1');

  const response = await fetch(url.toString(), {
    headers: {
      Accept: 'application/json',
    },
  });
  if (!response.ok) {
    throw new Error('Location lookup service could not resolve this device.');
  }

  const body = await response.json() as ReverseGeocodeResponse;
  const label = formatClientLocationLabel(body);
  if (!label) {
    throw new Error('Location lookup returned no usable place label.');
  }
  return label;
}

function RequiredSetupRow({
  label,
  detail,
  ready,
  action,
}: {
  label: string;
  detail: string;
  ready: boolean;
  action?: ReactNode;
}) {
  const statusSemantic = resolveStateStatusSemantic(ready ? 'ready' : 'required');

  return (
    <div className="flex flex-wrap items-start justify-between gap-3 border-b border-[var(--vel-color-border)] py-2 last:border-b-0">
      <div className="min-w-0 flex-1">
        <h4 className="text-sm font-medium leading-5 text-[var(--vel-color-text)]">{label}</h4>
        <p className="text-xs leading-5 text-[var(--vel-color-muted)]">{detail}</p>
      </div>
      <div className="flex shrink-0 items-center gap-2">
        <SystemDocumentStatusChip tone={statusSemantic.tone}>
          {statusSemantic.label}
        </SystemDocumentStatusChip>
        {action}
      </div>
    </div>
  );
}

export function CoreSettingsDetail({
  settings,
  integrations,
  onCommitSettingField,
  onUpdateCoreSettings,
  onUpdateSettings,
  onPatchTodoist,
  onJumpToTarget,
}: {
  settings: SettingsData | null;
  integrations: IntegrationsData;
  onCommitSettingField: (key: 'node_display_name' | 'timezone' | 'tailscale_base_url' | 'lan_base_url', value: string) => Promise<void>;
  onUpdateCoreSettings: (patch: Record<string, unknown>) => Promise<void>;
  onUpdateSettings: (patch: Record<string, unknown>) => Promise<void>;
  onPatchTodoist: (patch: Record<string, unknown>) => Promise<void>;
  onJumpToTarget: (target: SystemNavigationTarget) => void;
}) {
  const coreSettings = settings?.core_settings;
  const developerMode = coreSettings?.developer_mode ?? false;
  const [autoLocationState, setAutoLocationState] = useState<'idle' | 'saving' | 'done' | 'error'>('idle');
  const [autoLocationMessage, setAutoLocationMessage] = useState<string | null>(null);
  const [writebackConfirmation, setWritebackConfirmation] = useState<null | {
    title: string;
    detail: string;
    actionLabel: string;
    onConfirm: () => Promise<void>;
  }>(null);
  const inferredNodeName = useMemo(() => inferHostNodeDisplayName(), []);
  const inferredTimezone = useMemo(() => inferHostTimezone(), []);
  const nodeInferenceCommitted = useRef(false);
  const timezoneInferenceCommitted = useRef(false);
  const coreSetupStatus = useMemo(
    () => buildCoreSetupStatus(settings, integrations),
    [integrations, settings],
  );
  const requiredSetupSemantic = resolveStateStatusSemantic(coreSetupStatus.ready ? 'ready' : 'blocked');
  const hasConfiguredLlm = Boolean(
    settings?.llm?.default_chat_profile_id
    && settings.llm.profiles.some(
      (profile) => profile.enabled && profile.id === settings.llm?.default_chat_profile_id,
    ),
  );
  const hasSyncedProvider = Boolean(
    integrations.google_calendar.configured || integrations.todoist.configured,
  );
  const hasAgentProfile = Boolean(
    hasMeaningfulText(coreSettings?.agent_profile?.role)
    || hasMeaningfulText(coreSettings?.agent_profile?.preferences)
    || hasMeaningfulText(coreSettings?.agent_profile?.constraints)
    || hasMeaningfulText(coreSettings?.agent_profile?.freeform),
  );
  const embeddedRoutePreview = useMemo(
    () => maybeBuildEmbeddedLinkingRequestDraft({
      sync_base_url: settings?.sync_base_url ?? null,
      tailscale_base_url: settings?.tailscale_base_url ?? null,
      lan_base_url: settings?.lan_base_url ?? null,
      public_base_url: settings?.public_base_url ?? null,
    }),
    [
      settings?.sync_base_url,
      settings?.tailscale_base_url,
      settings?.lan_base_url,
      settings?.public_base_url,
    ],
  );

  useEffect(() => {
    if (hasMeaningfulText(settings?.node_display_name) || !inferredNodeName || nodeInferenceCommitted.current) {
      return;
    }
    nodeInferenceCommitted.current = true;
    void onCommitSettingField('node_display_name', inferredNodeName);
  }, [inferredNodeName, onCommitSettingField, settings?.node_display_name]);

  useEffect(() => {
    if (hasMeaningfulText(settings?.timezone) || !inferredTimezone || timezoneInferenceCommitted.current) {
      return;
    }
    timezoneInferenceCommitted.current = true;
    void onCommitSettingField('timezone', inferredTimezone);
  }, [inferredTimezone, onCommitSettingField, settings?.timezone]);

  async function autoSetClientLocation() {
    setAutoLocationState('saving');
    setAutoLocationMessage('Resolving browser location…');
    try {
      const label = await lookupClientLocationLabel();
      await onUpdateCoreSettings({ client_location_label: label });
      setAutoLocationState('done');
      setAutoLocationMessage(`Updated from browser location: ${label}`);
    } catch (error) {
      setAutoLocationState('error');
      setAutoLocationMessage(error instanceof Error ? error.message : 'Location lookup failed.');
    }
  }

  async function runConfirmedWritebackChange() {
    if (!writebackConfirmation) return;
    const pending = writebackConfirmation;
    setWritebackConfirmation(null);
    await pending.onConfirm();
  }

  return (
    <div className="space-y-4">
      <SystemDocumentList>
        {!coreSetupStatus.ready && (
          <SystemDocumentItem
            id={systemChildAnchor('core_settings', 'required-setup')}
            title="Required setup"
            subtitle="Vel stays partially disabled until every required Core item is saved."
            trailing={<SystemDocumentStatusChip tone={requiredSetupSemantic.tone}>{requiredSetupSemantic.label}</SystemDocumentStatusChip>}
          >
            <>
              <p className="rounded-[18px] border border-amber-500/30 bg-amber-950/30 px-3 py-2 text-sm leading-6 text-amber-100">
                Vel will not be fully functional until required Core settings are submitted. Required items are marked below, and host details are auto-inferred when possible.
              </p>
              <div className="space-y-0.5 rounded-[18px] border border-[var(--vel-color-border)] bg-[var(--vel-color-panel)]/35 px-3 py-1.5">
                <RequiredSetupRow
                  label="Your name"
                  detail="Used in operator-facing setup, nudges, and proof flows."
                  ready={hasMeaningfulText(coreSettings?.user_display_name)}
                />
                <RequiredSetupRow
                  label="Node name"
                  detail={inferredNodeName ? `Auto-inferred from this host as ${inferredNodeName}.` : 'Required so Vel can identify this authority node clearly.'}
                  ready={hasMeaningfulText(settings?.node_display_name)}
                />
                <RequiredSetupRow
                  label="Agent profile"
                  detail="At least one role, preference, constraint, or freeform note is required."
                  ready={hasAgentProfile}
                />
                <RequiredSetupRow
                  label="LLM integration"
                  detail="A default enabled chat profile is required before the composer can work."
                  ready={hasConfiguredLlm}
                  action={(
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => onJumpToTarget(systemTargetForProvider('llm_routing'))}
                    >
                      Open LLM routing
                    </Button>
                  )}
                />
                <RequiredSetupRow
                  label="Synced provider"
                  detail="Connect at least Google Calendar or Todoist so Now has grounded external truth."
                  ready={hasSyncedProvider}
                  action={(
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => onJumpToTarget(systemTargetForProvider('google_calendar'))}
                    >
                      Open integrations
                    </Button>
                  )}
                />
              </div>
            </>
          </SystemDocumentItem>
        )}

        <SystemDocumentItem
          id={systemChildAnchor('core_settings', 'writeback-controls')}
          title="Writeback safeguards"
          subtitle="Top-level upstream task mutation policy. Changes here require explicit confirmation."
        >
          <>
            <SystemDocumentToggleRow
              id={SYSTEM_TASKS_ANCHORS.writebackEnabled}
              title="Bounded external writeback"
              detail="SAFE MODE leaves upstream task mutations off until you explicitly enable this lane."
              value={settings?.writeback_enabled === true}
              onToggle={() => setWritebackConfirmation({
                title: settings?.writeback_enabled ? 'Disable external writeback?' : 'Enable external writeback?',
                detail: settings?.writeback_enabled
                  ? 'Vel will stop applying upstream task changes until you re-enable bounded writeback.'
                  : 'Vel will be allowed to apply bounded upstream task changes when a capability below is enabled.',
                actionLabel: settings?.writeback_enabled ? 'Disable writeback' : 'Enable writeback',
                onConfirm: () => onUpdateSettings({ writeback_enabled: !settings?.writeback_enabled }),
              })}
            />
            {([
              ['completion_status', SYSTEM_TASKS_ANCHORS.todoistCompletionStatus, 'Todoist completion status', 'complete and reopen Todoist-backed tasks'],
              ['due_date', SYSTEM_TASKS_ANCHORS.todoistDueDate, 'Todoist due date', 'push due-date changes to Todoist'],
              ['tags', SYSTEM_TASKS_ANCHORS.todoistTags, 'Todoist tags', 'write canonical task tags as Todoist labels'],
            ] as const).map(([key, id, title, capability]) => {
              const enabled = integrations.todoist.write_capabilities[key];
              return (
                <SystemDocumentToggleRow
                  key={key}
                  id={id}
                  title={title}
                  detail={`Allow Vel to ${capability}.`}
                  value={enabled}
                  onToggle={() => setWritebackConfirmation({
                    title: `${enabled ? 'Disable' : 'Enable'} ${title.toLowerCase()} writeback?`,
                    detail: enabled
                      ? `Vel will stop using this Todoist write capability.`
                      : `Vel will be allowed to ${capability} when bounded writeback is on.`,
                    actionLabel: `${enabled ? 'Disable' : 'Enable'} writeback`,
                    onConfirm: () => onPatchTodoist({ write_capabilities: { [key]: !enabled } }),
                  })}
                />
              );
            })}
          </>
        </SystemDocumentItem>

        <SystemDocumentItem
          id={systemChildAnchor('core_settings', 'user-info')}
          title="User info"
          subtitle="About the person using this Vel node."
        >
          <>
            <SystemDocumentField
              label="Your name *"
              fieldId={SYSTEM_CORE_SETTING_ANCHORS.userDisplayName}
              value={coreSettings?.user_display_name ?? ''}
              placeholder="Required before Vel can operate normally"
              onCommit={(value) => onUpdateCoreSettings({ user_display_name: value })}
            />
            <SystemDocumentField
              label="What Vel should know about you *"
              fieldId={SYSTEM_CORE_SETTING_ANCHORS.agentProfileFreeform}
              value={coreSettings?.agent_profile?.freeform ?? ''}
              multiline
              placeholder="What should every provider know about you by default?"
              onCommit={(value) => onUpdateCoreSettings({ agent_profile: { freeform: value } })}
            />
          </>
        </SystemDocumentItem>

        <SystemDocumentItem
          id={systemChildAnchor('core_settings', 'node-client')}
          title="Node / client"
          subtitle="About this authority node, client context, and local routing."
        >
          <>
            <SystemDocumentField
              label="Node name *"
              fieldId={SYSTEM_CORE_SETTING_ANCHORS.nodeDisplayName}
              value={settings?.node_display_name ?? ''}
              placeholder={inferredNodeName ?? 'Required host label'}
              onCommit={(value) => onCommitSettingField('node_display_name', value)}
            />
            <SystemDocumentField
              label="Timezone"
              fieldId="core-settings-timezone"
              value={settings?.timezone ?? ''}
              placeholder={inferredTimezone ?? 'Auto-inferred from host when available'}
              onCommit={(value) => onCommitSettingField('timezone', value)}
            />
            <SystemDocumentField
              label="Client location"
              value={coreSettings?.client_location_label ?? ''}
              onCommit={(value) => onUpdateCoreSettings({ client_location_label: value })}
            />
            <div className="flex flex-wrap items-center gap-2 border-b border-[var(--vel-color-border)] py-1.5">
              <Button
                variant="outline"
                size="sm"
                loading={autoLocationState === 'saving'}
                aria-label="Auto-set client location"
                onClick={() => {
                  void autoSetClientLocation();
                }}
              >
                Auto-set
              </Button>
              <span className="text-xs leading-5 text-[var(--vel-color-muted)]">
                Use browser permission and OpenStreetMap reverse geocoding to fill this field.
              </span>
              {autoLocationMessage ? (
                <p
                  className={cn(
                    'w-full text-xs leading-5',
                    autoLocationState === 'error' ? 'text-amber-200' : 'text-[var(--vel-color-muted)]',
                  )}
                >
                  {autoLocationMessage}
                </p>
              ) : null}
            </div>
            <SystemDocumentField
              label="Tailscale base URL"
              value={settings?.tailscale_base_url ?? ''}
              onCommit={(value) => onCommitSettingField('tailscale_base_url', value)}
            />
            <SystemDocumentField
              label="LAN base URL"
              value={settings?.lan_base_url ?? ''}
              onCommit={(value) => onCommitSettingField('lan_base_url', value)}
            />
            {embeddedRoutePreview?.route_candidates.length ? (
              <div className="border-b border-[var(--vel-color-border)] py-1.5">
                <p className="text-[11px] uppercase tracking-[0.18em] text-[var(--vel-color-muted)]">
                  Embedded route preview
                </p>
                <p className="mt-1 text-xs leading-5 text-[var(--vel-color-muted)]">
                  {embeddedRoutePreview.route_candidates
                    .map((route) => `${route.label}: ${route.baseUrl}`)
                    .join(' | ')}
                </p>
              </div>
            ) : null}
          </>
        </SystemDocumentItem>

        <SystemDocumentItem
          id={systemChildAnchor('core_settings', 'about-agent')}
          title="About agent"
          subtitle="How Vel should interpret your role and work with you."
        >
          <>
            <SystemDocumentField
              label="Agent role"
              fieldId="core-settings-agent-profile-role"
              value={coreSettings?.agent_profile?.role ?? ''}
              placeholder="Required somewhere in this section"
              onCommit={(value) => onUpdateCoreSettings({ agent_profile: { role: value } })}
            />
            <SystemDocumentField
              label="Working preferences"
              value={coreSettings?.agent_profile?.preferences ?? ''}
              onCommit={(value) => onUpdateCoreSettings({ agent_profile: { preferences: value } })}
            />
            <SystemDocumentField
              label="Constraints"
              value={coreSettings?.agent_profile?.constraints ?? ''}
              onCommit={(value) => onUpdateCoreSettings({ agent_profile: { constraints: value } })}
            />
          </>
        </SystemDocumentItem>

        <SystemDocumentItem
          id={systemChildAnchor('core_settings', 'developer-controls')}
          title="Developer controls"
          subtitle="Only needed when you want to inspect or override MVP setup behavior."
        >
          <>
            <SystemDocumentToggleRow
              title="Developer mode"
              detail="Reveal deeper runtime controls and setup overrides that are not needed for normal MVP operation."
              value={developerMode}
              onToggle={() => void onUpdateCoreSettings({ developer_mode: !developerMode })}
            />
            {developerMode ? (
              <SystemDocumentToggleRow
                title="Bypass setup gate"
                detail="Allow the composer and task bar before minimum Core setup is complete."
                value={coreSettings?.bypass_setup_gate ?? false}
                onToggle={() => void onUpdateCoreSettings({ bypass_setup_gate: !(coreSettings?.bypass_setup_gate ?? false) })}
              />
            ) : null}
          </>
        </SystemDocumentItem>
      </SystemDocumentList>
      {writebackConfirmation ? (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 px-4" role="dialog" aria-modal="true" aria-label={writebackConfirmation.title}>
          <div className="w-full max-w-lg rounded-[24px] border border-[var(--vel-color-border)] bg-[var(--vel-color-panel)] p-5 shadow-[0_24px_60px_rgba(0,0,0,0.35)]">
            <p className="text-[11px] uppercase tracking-[0.16em] text-[var(--vel-color-accent-soft)]">Confirm writeback change</p>
            <h3 className="mt-2 text-xl font-semibold tracking-tight text-[var(--vel-color-text)]">{writebackConfirmation.title}</h3>
            <p className="mt-3 text-sm leading-6 text-[var(--vel-color-muted)]">{writebackConfirmation.detail}</p>
            <div className="mt-5 flex justify-end gap-2">
              <Button variant="ghost" onClick={() => setWritebackConfirmation(null)}>Cancel</Button>
              <Button variant="primary" onClick={() => { void runConfirmedWritebackChange(); }}>{writebackConfirmation.actionLabel}</Button>
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
