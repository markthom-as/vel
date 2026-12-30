import { buildViewContext, type ViewContextEnvelope } from '../../data/viewContext';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { loadAgentInspect } from '../../data/agent-grounding';
import {
  buildCoreSetupStatus,
  buildEmbeddedLinkingRequestDraft,
  issuePairingToken,
  loadClusterBootstrap,
  loadClusterWorkers,
  loadDiagnostics,
  disconnectGoogleCalendar,
  disconnectTodoist,
  loadIntegrationConnections,
  loadIntegrations,
  loadLinkingStatus,
  redeemPairingToken,
  revokeLinkedNode,
  loadSettings,
  operatorQueryKeys,
  startGoogleCalendarAuth,
  syncSource,
  updateGoogleCalendarIntegration,
  updateSettings,
  updateTodoistIntegration,
  updateWebSettings,
} from '../../data/operator';
import { contextQueryKeys } from '../../data/context';
import { invalidateQuery, setQueryData, useQuery } from '../../data/query';
import type {
  AgentInspectData,
  ClusterBootstrapData,
  ClusterWorkersData,
  IntegrationCalendarData,
  IntegrationConnectionData,
  DiagnosticsData,
  IntegrationsData,
  LinkedNodeData,
  SettingsData,
} from '../../types';
import { SettingsIcon } from '../../core/Icons';
import { SurfaceState } from '../../core/SurfaceState';
import { uiFonts } from '../../core/Theme';
import {
  buildGroupedSystemNav,
  buildSystemSubsectionChildren,
  resolveNavigableSystemAnchor,
  type SystemSidebarChild,
} from './SystemNavigationModel';
import { renderSystemSubsection } from './SystemSectionContent';
import { SystemSidebarNav } from './SystemSidebarNav';
import { SystemSurfaceLayout } from './SystemSurfaceLayout';
import {
  llmRoutingProfiles,
  providerSummaries,
  type IntegrationActionId,
} from './SystemProvidersSection';
import {
  defaultSubsectionForSystemSection as defaultSubsection,
  resolveSystemTarget,
  SYSTEM_SECTION_BY_SUBSECTION as SECTION_BY_SUBSECTION,
  SYSTEM_SECTION_ORDER as SECTION_ORDER,
  type SystemNavigationTarget,
  type SystemSectionKey,
  type SystemSubsectionKey,
} from './systemNavigation';

interface SystemViewProps {
  onViewContextChange?: (context: ViewContextEnvelope) => void;
  target?: SystemNavigationTarget;
}

const EMPTY_CONNECTIONS: IntegrationConnectionData[] = [];
const EMPTY_LINKED_NODES: LinkedNodeData[] = [];

const DEVELOPER_ONLY_BLOCKER_CODES = new Set([
  'writeback_disabled',
  'no_matching_write_grant',
]);

function visibleBlockers(
  blockers: AgentInspectData['blockers'],
  developerMode: boolean,
) {
  return developerMode
    ? blockers
    : blockers.filter((blocker) => !DEVELOPER_ONLY_BLOCKER_CODES.has(blocker.code));
}

function focusSystemNode(anchor: string) {
  const node = document.getElementById(anchor);
  if (!(node instanceof HTMLElement)) {
    return;
  }
  node.scrollIntoView({ block: 'start', behavior: 'smooth' });
  const focusTarget =
    node instanceof HTMLInputElement
    || node instanceof HTMLTextAreaElement
    || node instanceof HTMLButtonElement
      ? node
      : node.querySelector<HTMLElement>('input, textarea, button, [tabindex]:not([tabindex="-1"])');
  focusTarget?.focus({ preventScroll: true });
}

function scheduleFocusSystemNode(anchor: string) {
  if (typeof window === 'undefined') {
    return;
  }
  window.requestAnimationFrame(() => {
    window.requestAnimationFrame(() => {
      focusSystemNode(anchor);
    });
  });
}

function formatDiagnosticsLabel(value: string) {
  return value
    .split(/[_-]+/)
    .filter(Boolean)
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(' ');
}

function applyReturnedSettings(settingsKey: readonly (string | number | boolean | null | undefined)[], response: {
  ok: boolean;
  data?: SettingsData | null;
}) {
  if (response.ok && response.data) {
    setQueryData<SettingsData | null>(settingsKey, response.data);
    return;
  }
  invalidateQuery(settingsKey, { refetch: true });
}

type GoogleCalendarSettingsPatch = {
  id: string;
  sync_enabled?: boolean;
  display_enabled?: boolean;
};

type GoogleCalendarPatchRequest = {
  calendar_settings?: GoogleCalendarSettingsPatch[];
};

function applyGoogleCalendarSettingsPatch(
  calendars: IntegrationCalendarData[],
  patches: GoogleCalendarSettingsPatch[],
): IntegrationCalendarData[] {
  const patchesById = new Map(patches.map((patch) => [patch.id, patch]));
  return calendars.map((calendar) => {
    const patch = patchesById.get(calendar.id);
    if (!patch) {
      return calendar;
    }
    const syncEnabled = patch.sync_enabled ?? calendar.sync_enabled;
    const displayEnabled = syncEnabled && (patch.display_enabled ?? calendar.display_enabled);
    return {
      ...calendar,
      sync_enabled: syncEnabled,
      display_enabled: displayEnabled,
    };
  });
}

function applyOptimisticGoogleCalendarPatch(
  current: IntegrationsData | null | undefined,
  patch: GoogleCalendarPatchRequest,
): IntegrationsData | null | undefined {
  if (!current || !patch.calendar_settings) {
    return current;
  }
  const calendars = applyGoogleCalendarSettingsPatch(
    current.google_calendar.calendars,
    patch.calendar_settings,
  );
  return {
    ...current,
    google_calendar: {
      ...current.google_calendar,
      calendars,
      all_calendars_selected: calendars.every((calendar) => calendar.sync_enabled),
    },
  };
}

function googleCalendarPatchSatisfied(
  current: IntegrationsData['google_calendar'] | null | undefined,
  patch: GoogleCalendarPatchRequest,
): boolean {
  if (!current || !patch.calendar_settings) {
    return true;
  }
  const calendarsById = new Map(current.calendars.map((calendar) => [calendar.id, calendar]));
  return patch.calendar_settings.every((calendarPatch) => {
    const calendar = calendarsById.get(calendarPatch.id);
    if (!calendar) {
      return false;
    }
    if (calendarPatch.sync_enabled !== undefined && calendar.sync_enabled !== calendarPatch.sync_enabled) {
      return false;
    }
    if (
      calendarPatch.display_enabled !== undefined
      && calendar.display_enabled !== (calendar.sync_enabled && calendarPatch.display_enabled)
    ) {
      return false;
    }
    return true;
  });
}

export function SystemView({ target, onViewContextChange }: SystemViewProps) {
  const inspectKey = useMemo(() => operatorQueryKeys.agentInspect(), []);
  const diagnosticsKey = useMemo(() => operatorQueryKeys.diagnostics(), []);
  const integrationsKey = useMemo(() => operatorQueryKeys.integrations(), []);
  const connectionsKey = useMemo(() => operatorQueryKeys.integrationConnections(), []);
  const clusterBootstrapKey = useMemo(() => operatorQueryKeys.clusterBootstrap(), []);
  const clusterWorkersKey = useMemo(() => operatorQueryKeys.clusterWorkers(), []);
  const linkingStatusKey = useMemo(() => operatorQueryKeys.linkingStatus(), []);
  const settingsKey = useMemo(() => operatorQueryKeys.settings(), []);
  const nowKey = useMemo(() => contextQueryKeys.now(), []);
  const initialTarget = resolveSystemTarget(target);
  const [activeSection, setActiveSection] = useState<SystemSectionKey>(initialTarget.section);
  const [activeSubsection, setActiveSubsection] = useState<SystemSubsectionKey>(initialTarget.subsection);
  const [pendingAction, setPendingAction] = useState<IntegrationActionId | null>(null);
  const [actionMessage, setActionMessage] = useState<string | null>(null);
  const [sidebarFilter, setSidebarFilter] = useState('');
  const [activeChildAnchor, setActiveChildAnchor] = useState<string | null>(target?.anchor ?? null);
  const [optimisticGoogleCalendar, setOptimisticGoogleCalendar] = useState<IntegrationsData['google_calendar'] | null>(null);
  const searchActive = sidebarFilter.trim().length > 0;
  const viewContext = useMemo(() => buildViewContext({
    view: 'system', subview: activeSubsection, searchActive,
  }), [activeSubsection, searchActive]);
  useEffect(() => {
    onViewContextChange?.(viewContext);
  }, [onViewContextChange, viewContext]);

  const {
    data: inspect,
    loading: inspectLoading,
    error: inspectError,
  } = useQuery<AgentInspectData | null>(
    inspectKey,
    async () => {
      const response = await loadAgentInspect();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load system grounding');
      }
      return response.data;
    },
  );
  const {
    data: diagnostics = null,
  } = useQuery<DiagnosticsData | null>(
    diagnosticsKey,
    async () => {
      const response = await loadDiagnostics();
      if (!response.ok || !response.data) {
        return null;
      }
      return response.data;
    },
  );
  const {
    data: integrations,
    loading: integrationsLoading,
    error: integrationsError,
  } = useQuery<IntegrationsData | null>(
    integrationsKey,
    async () => {
      const response = await loadIntegrations();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load integration state');
      }
      return response.data;
    },
  );
  const {
    data: connections = EMPTY_CONNECTIONS,
    loading: connectionsLoading,
    error: connectionsError,
  } = useQuery<IntegrationConnectionData[]>(
    connectionsKey,
    async () => {
      const response = await loadIntegrationConnections({ includeDisabled: true });
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load account connections');
      }
      return response.data;
    },
  );
  const {
    data: settings,
    loading: settingsLoading,
    error: settingsError,
  } = useQuery<SettingsData | null>(
    settingsKey,
    async () => {
      const response = await loadSettings();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load system settings');
      }
      return response.data;
    },
  );
  const pairingQueryEnabled = activeSubsection === 'pairing';
  const {
    data: clusterBootstrap = null,
    loading: clusterBootstrapLoading,
    error: clusterBootstrapError,
    refetch: refetchClusterBootstrap,
  } = useQuery<ClusterBootstrapData | null>(
    clusterBootstrapKey,
    async () => {
      const response = await loadClusterBootstrap();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load cluster bootstrap');
      }
      return response.data;
    },
    { enabled: pairingQueryEnabled },
  );
  const {
    data: clusterWorkers = null,
    loading: clusterWorkersLoading,
    error: clusterWorkersError,
    refetch: refetchClusterWorkers,
  } = useQuery<ClusterWorkersData | null>(
    clusterWorkersKey,
    async () => {
      const response = await loadClusterWorkers();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load cluster workers');
      }
      return response.data;
    },
    { enabled: pairingQueryEnabled },
  );
  const {
    data: linkedNodes = EMPTY_LINKED_NODES,
    loading: linkingStatusLoading,
    error: linkingStatusError,
    refetch: refetchLinkingStatus,
  } = useQuery<LinkedNodeData[]>(
    linkingStatusKey,
    async () => {
      const response = await loadLinkingStatus();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to load linking status');
      }
      return response.data;
    },
    { enabled: pairingQueryEnabled },
  );

  const renderedIntegrations = useMemo(() => {
    if (!integrations || !optimisticGoogleCalendar) {
      return integrations;
    }
    return {
      ...integrations,
      google_calendar: optimisticGoogleCalendar,
    };
  }, [integrations, optimisticGoogleCalendar]);

  useEffect(() => {
    if (!pairingQueryEnabled) {
      return;
    }
    const hasLinkedNode = linkedNodes.some((node) => node.status === 'linked');
    if (hasLinkedNode) {
      return;
    }
    const interval = window.setInterval(() => {
      void refetchClusterBootstrap().catch(() => undefined);
      void refetchClusterWorkers().catch(() => undefined);
      void refetchLinkingStatus().catch(() => undefined);
    }, 4000);
    return () => window.clearInterval(interval);
  }, [
    linkedNodes,
    pairingQueryEnabled,
    refetchClusterBootstrap,
    refetchClusterWorkers,
    refetchLinkingStatus,
  ]);

  useEffect(() => {
    if (!optimisticGoogleCalendar || !integrations) {
      return;
    }
    if (
      integrations.google_calendar.calendars === optimisticGoogleCalendar.calendars
      && integrations.google_calendar.all_calendars_selected === optimisticGoogleCalendar.all_calendars_selected
    ) {
      setOptimisticGoogleCalendar(null);
    }
  }, [integrations, optimisticGoogleCalendar]);

  const providers = useMemo(() => renderedIntegrations ? providerSummaries(renderedIntegrations) : [], [renderedIntegrations]);
  const llmProfiles = useMemo(() => llmRoutingProfiles(settings), [settings]);
  const projects = useMemo(() => inspect?.grounding.projects ?? [], [inspect?.grounding.projects]);
  const capabilityGroups = useMemo(() => inspect?.capabilities.groups ?? [], [inspect?.capabilities.groups]);
  const developerMode = settings?.core_settings?.developer_mode ?? false;
  const coreSetupStatus = buildCoreSetupStatus(settings ?? null, renderedIntegrations);
  const filteredBlockers = useMemo(() => visibleBlockers(inspect?.blockers ?? [], developerMode), [inspect?.blockers, developerMode]);
  const subsectionChildren = useMemo<Record<SystemSubsectionKey, SystemSidebarChild[]>>(
    () => buildSystemSubsectionChildren({
      coreSetupReady: coreSetupStatus.ready,
      developerMode,
      filteredBlockers,
      people: inspect?.grounding.people ?? [],
      providers,
      llmProfiles,
      connections,
      projects,
      capabilityGroups,
    }),
    [capabilityGroups, connections, coreSetupStatus.ready, developerMode, filteredBlockers, inspect?.grounding.people, llmProfiles, projects, providers],
  );

  const { anchor: targetAnchor, section: targetSection, subsection: targetSubsection } = target ?? {};
  useEffect(() => {
    const resolved = resolveSystemTarget({ anchor: targetAnchor, section: targetSection, subsection: targetSubsection });
    setActiveSection(resolved.section);
    setActiveSubsection(resolved.subsection);
    setActiveChildAnchor(targetAnchor ?? null);
    scheduleFocusSystemNode(targetAnchor ?? resolved.subsection);
  }, [targetAnchor, targetSection, targetSubsection]);

  const jumpToTarget = useCallback((nextTarget: SystemNavigationTarget) => {
    const resolved = resolveSystemTarget(nextTarget);
    setActiveSection(resolved.section);
    setActiveSubsection(resolved.subsection);
    setActiveChildAnchor(nextTarget.anchor ?? null);
    scheduleFocusSystemNode(nextTarget.anchor ?? resolved.subsection);
  }, []);

  useEffect(() => {
    const resolvedAnchor = resolveNavigableSystemAnchor(
      activeSubsection,
      activeChildAnchor,
      subsectionChildren,
    );
    if (resolvedAnchor === activeChildAnchor) {
      return;
    }
    setActiveChildAnchor(resolvedAnchor);
    if (resolvedAnchor) {
      scheduleFocusSystemNode(resolvedAnchor);
    }
  }, [activeChildAnchor, activeSubsection, subsectionChildren]);

  useEffect(() => {
    if (typeof window === 'undefined' || typeof IntersectionObserver === 'undefined') return;
    const childNodes = (subsectionChildren[activeSubsection] ?? [])
      .map((item) => document.getElementById(item.id))
      .filter((node): node is HTMLElement => Boolean(node));
    if (childNodes.length === 0) return;
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((entry) => entry.isIntersecting)
          .sort((a, b) => b.intersectionRatio - a.intersectionRatio)[0];
        if (!visible) return;
        setActiveChildAnchor(visible.target.id);
      },
      { rootMargin: '-20% 0px -66% 0px', threshold: [0.1, 0.5, 0.8] },
    );
    childNodes.forEach((node) => observer.observe(node));
    return () => observer.disconnect();
  }, [activeSubsection, subsectionChildren]);

  useEffect(() => {
    if (developerMode || activeSection !== 'control') {
      return;
    }
    setActiveSection('overview');
    setActiveSubsection(defaultSubsection('overview'));
    setActiveChildAnchor(null);
  }, [activeSection, developerMode]);

  if (inspectLoading || integrationsLoading || connectionsLoading || settingsLoading) {
    return <SurfaceState message="Loading canonical system state…" layout="centered" />;
  }

  const error = inspectError ?? integrationsError ?? connectionsError ?? settingsError;
  if (error) {
    return <SurfaceState message={error} layout="centered" tone="warning" />;
  }

  if (!inspect || !renderedIntegrations) {
    return <SurfaceState message="No canonical system state is available yet." layout="centered" />;
  }
  const preferences = {
    denseRows: settings?.web_settings?.dense_rows ?? true,
    tabularNumbers: settings?.web_settings?.tabular_numbers ?? true,
    reducedMotion: settings?.web_settings?.reduced_motion ?? false,
    strongFocus: settings?.web_settings?.strong_focus ?? true,
    dockedActionBar: settings?.web_settings?.docked_action_bar ?? true,
    semanticAliases: settings?.web_settings?.semantic_aliases ?? {},
  };
  const { sectionOrder, groupedNav } = buildGroupedSystemNav({
    developerMode,
    sidebarFilter,
    subsectionChildren,
  });
  const subsectionMeta = sectionOrder.flatMap((section) => section.items).find((item) => item.key === activeSubsection)
    ?? sectionOrder[0]?.items[0]
    ?? SECTION_ORDER[0].items[0];
  const activeSubsectionContent = renderSystemSubsection({
    subsection: subsectionMeta.key,
    inspect,
    providers,
    integrations: renderedIntegrations,
    connections,
    clusterBootstrap,
    clusterWorkers,
    linkedNodes,
    projects,
    capabilityGroups,
    settings: settings ?? null,
    pendingAction,
    onRunIntegrationAction: runIntegrationAction,
    blockers: inspect.blockers,
    preferences,
    onTogglePreference: async (key) => {
      const patchMap = {
        denseRows: 'dense_rows',
        tabularNumbers: 'tabular_numbers',
        reducedMotion: 'reduced_motion',
        strongFocus: 'strong_focus',
        dockedActionBar: 'docked_action_bar',
      } as const;
      const response = await updateWebSettings({
        [patchMap[key]]: !preferences[key],
      });
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update web settings');
      }
      applyReturnedSettings(settingsKey, response);
    },
    onUpdateSemanticAliases: async (aliases) => {
      const response = await updateWebSettings({
        semantic_aliases: aliases,
      });
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update semantic alias settings');
      }
      applyReturnedSettings(settingsKey, response);
    },
    onCommitSettingField: async (key, value) => {
      let patch: Record<string, unknown> = { [key]: value };
      if (key === 'tailscale_base_url' || key === 'lan_base_url') {
        const routeLabel = key === 'tailscale_base_url' ? 'tailscale' : 'lan';
        const draft = buildEmbeddedLinkingRequestDraft({
          sync_base_url: null,
          tailscale_base_url: key === 'tailscale_base_url' ? value : settings?.tailscale_base_url ?? null,
          lan_base_url: key === 'lan_base_url' ? value : settings?.lan_base_url ?? null,
          public_base_url: null,
        });
        const normalizedRoute = draft.route_candidates.find((route) => route.label === routeLabel);
        patch = { [key]: normalizedRoute?.baseUrl ?? '' };
      }
      const response = await updateSettings(patch);
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update settings');
      }
      applyReturnedSettings(settingsKey, response);
    },
    onUpdateCoreSettings: async (patch) => {
      const response = await updateSettings({ core_settings: patch });
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update core settings');
      }
      applyReturnedSettings(settingsKey, response);
    },
    onUpdateSettings: async (patch) => {
      const response = await updateSettings(patch);
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update settings');
      }
      applyReturnedSettings(settingsKey, response);
    },
    developerMode,
    onUpdateLlmSettings: async (patch) => {
      const response = await updateSettings({ llm: patch });
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update LLM settings');
      }
      applyReturnedSettings(settingsKey, response);
    },
    onPatchGoogleCalendar: async (patch) => {
      const previousIntegrations = integrations;
      const optimisticIntegrations = applyOptimisticGoogleCalendarPatch(
        renderedIntegrations,
        patch as GoogleCalendarPatchRequest,
      );
      setOptimisticGoogleCalendar(optimisticIntegrations?.google_calendar ?? null);
      setQueryData<IntegrationsData | null>(
        integrationsKey,
        (current) => applyOptimisticGoogleCalendarPatch(current, patch as GoogleCalendarPatchRequest) ?? current,
      );
      try {
        const response = await updateGoogleCalendarIntegration(patch);
        if (!response.ok) {
          throw new Error(response.error?.message ?? 'Failed to update Google Calendar settings');
        }
        const reconciledIntegrations = applyOptimisticGoogleCalendarPatch(
          response.data ?? null,
          patch as GoogleCalendarPatchRequest,
        ) ?? response.data ?? null;
        setOptimisticGoogleCalendar(
          googleCalendarPatchSatisfied(response.data?.google_calendar, patch as GoogleCalendarPatchRequest)
            ? null
            : reconciledIntegrations?.google_calendar ?? null,
        );
        setQueryData(integrationsKey, reconciledIntegrations);
        invalidateQuery(connectionsKey, { refetch: true });
        invalidateQuery(nowKey, { refetch: true });
      } catch (error) {
        setOptimisticGoogleCalendar(null);
        if (previousIntegrations) {
          setQueryData(integrationsKey, previousIntegrations);
        } else {
          invalidateQuery(integrationsKey, { refetch: true });
        }
        throw error;
      }
    },
    onPatchTodoist: async (patch) => {
      const response = await updateTodoistIntegration(patch);
      if (!response.ok) {
        throw new Error(response.error?.message ?? 'Failed to update Todoist settings');
      }
      invalidateQuery(integrationsKey, { refetch: true });
      invalidateQuery(connectionsKey, { refetch: true });
    },
    onStartGoogleAuth: async () => {
      const response = await startGoogleCalendarAuth();
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to start Google Calendar auth');
      }
      if (typeof window !== 'undefined' && typeof window.open === 'function') {
        window.open(response.data.auth_url, '_blank', 'noopener,noreferrer');
      }
      setActionMessage('Google Calendar auth opened in a new window.');
    },
    pairingLoading: clusterBootstrapLoading || clusterWorkersLoading || linkingStatusLoading,
    pairingError: clusterBootstrapError ?? clusterWorkersError ?? linkingStatusError,
    onIssuePairingToken: async (payload) => {
      const response = await issuePairingToken(payload);
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to issue pairing token');
      }
      invalidateQuery(clusterWorkersKey, { refetch: true });
      invalidateQuery(linkingStatusKey, { refetch: true });
      return response.data;
    },
    onRedeemPairingToken: async (payload) => {
      const response = await redeemPairingToken(payload);
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to redeem pairing token');
      }
      invalidateQuery(clusterBootstrapKey, { refetch: true });
      invalidateQuery(clusterWorkersKey, { refetch: true });
      invalidateQuery(linkingStatusKey, { refetch: true });
      return response.data;
    },
    onRevokeLinkedNode: async (nodeId) => {
      const response = await revokeLinkedNode(nodeId);
      if (!response.ok || !response.data) {
        throw new Error(response.error?.message ?? 'Failed to revoke linked node');
      }
      invalidateQuery(clusterBootstrapKey, { refetch: true });
      invalidateQuery(clusterWorkersKey, { refetch: true });
      invalidateQuery(linkingStatusKey, { refetch: true });
      return response.data;
    },
    onJumpToTarget: jumpToTarget,
  });
  const semanticSourceCount = diagnostics?.semantic_source_counts
    .reduce((total, count) => total + count.record_count, 0) ?? 0;
  const semanticSourceBreakdown = diagnostics?.semantic_source_counts.length
    ? diagnostics.semantic_source_counts
      .filter((count) => count.record_count > 0)
      .map((count) => `${formatDiagnosticsLabel(count.source_kind)} ${count.record_count}`)
      .join(' / ')
    : null;
  const activeConflictCount = diagnostics?.conflict_summary_counts
    .reduce((total, count) => total + count.case_count, 0) ?? 0;

  const topStats = [
    { label: 'Node', value: settings?.node_display_name?.trim() || diagnostics?.node_display_name || 'Unset' },
    { label: 'Client', value: settings?.core_settings?.client_location_label?.trim() || 'Unset' },
    { label: 'Timezone', value: settings?.timezone?.trim() || 'Unset' },
    { label: 'Mode', value: inspect.grounding.current_context?.mode ?? 'Unknown' },
    { label: 'Sync', value: diagnostics?.sync_status ?? 'Unknown' },
    { label: 'Workers', value: `${diagnostics?.active_workers ?? 0}` },
    { label: 'Recall Records', value: `${semanticSourceCount}`, detail: semanticSourceBreakdown },
    { label: 'Conflicts', value: `${activeConflictCount}` },
    { label: 'Providers', value: `${providers.length}` },
    { label: 'Accounts', value: `${connections.length}` },
    { label: 'Blockers', value: `${filteredBlockers.length}` },
  ];

  function selectSubsection(subsection: SystemSubsectionKey, anchor?: string | null) {
    const nextSection = SECTION_BY_SUBSECTION.get(subsection) ?? activeSection;
    const resolvedAnchor = resolveNavigableSystemAnchor(subsection, anchor ?? null, subsectionChildren);
    setActiveSection(nextSection);
    setActiveSubsection(subsection);
    setActiveChildAnchor(resolvedAnchor);
    scheduleFocusSystemNode(resolvedAnchor ?? subsection);
  }

  async function runIntegrationAction(actionId: IntegrationActionId) {
    setPendingAction(actionId);
    setActionMessage(null);
    try {
      if (actionId === 'google-disconnect') {
        const response = await disconnectGoogleCalendar();
        if (!response.ok) {
          throw new Error(response.error?.message ?? 'Failed to disconnect Google Calendar');
        }
      } else if (actionId === 'google-refresh') {
        const response = await syncSource('calendar');
        if (!response.ok) {
          throw new Error(response.error?.message ?? 'Failed to refresh Google Calendar');
        }
      } else if (actionId === 'todoist-disconnect') {
        const response = await disconnectTodoist();
        if (!response.ok) {
          throw new Error(response.error?.message ?? 'Failed to disconnect Todoist');
        }
      } else if (actionId === 'todoist-refresh') {
        const response = await syncSource('todoist');
        if (!response.ok) {
          throw new Error(response.error?.message ?? 'Failed to refresh Todoist');
        }
      }

      invalidateQuery(integrationsKey, { refetch: true });
      invalidateQuery(connectionsKey, { refetch: true });
      invalidateQuery(nowKey, { refetch: true });
      setActionMessage('Canonical action completed.');
    } catch (actionError) {
      setActionMessage(actionError instanceof Error ? actionError.message : String(actionError));
    } finally {
      setPendingAction(null);
    }
  }

  return (
    <SystemSurfaceLayout
      header={(
        <div className="border-b border-[var(--vel-color-border)] pb-3">
          <p className={`${uiFonts.display} inline-flex items-center gap-2 text-[11px] uppercase tracking-[0.16em] text-[var(--vel-color-muted)]`}>
            <SettingsIcon size={12} />
            <span>SYSTEM</span>
          </p>
        </div>
      )}
      stats={(
        <div className="flex flex-wrap gap-2">
          {topStats.map((item) => (
            <div
              key={item.label}
              className="min-w-[8rem] rounded-[14px] border border-[var(--vel-color-border)] bg-[rgba(255,255,255,0.02)] px-3 py-2"
            >
              <p className="text-[9px] uppercase tracking-[0.14em] text-[var(--vel-color-dim)]">
                {item.label}
              </p>
              <p className="mt-1 text-[12px] font-medium leading-4 text-[var(--vel-color-text)]">
                {item.value}
              </p>
              {item.detail ? (
                <p className="mt-1 max-w-[12rem] text-[10px] leading-4 text-[var(--vel-color-muted)]">
                  {item.detail}
                </p>
              ) : null}
            </div>
          ))}
        </div>
      )}
      sidebar={(
        <SystemSidebarNav
          sidebarFilter={sidebarFilter}
          onSidebarFilterChange={setSidebarFilter}
          groupedNav={groupedNav}
          activeSubsection={activeSubsection}
          activeChildAnchor={activeChildAnchor}
          subsectionChildren={subsectionChildren}
          onSelectSubsection={selectSubsection}
        />
      )}
      content={(
        <>
          {actionMessage ? (
            <div className="rounded-[18px] border border-[var(--vel-color-border)] bg-[rgba(255,255,255,0.025)] px-4 py-3 text-[13px] leading-5 text-[var(--vel-color-text)]">
              {actionMessage}
            </div>
          ) : null}

          <section
            id={subsectionMeta.key}
            className="scroll-mt-24 rounded-[24px] border border-[var(--vel-color-border)] bg-[rgba(255,255,255,0.02)] px-5 py-5"
            aria-label={subsectionMeta.label}
          >
            <h1 className="sr-only">{subsectionMeta.label}</h1>
            {activeSubsectionContent}
          </section>
        </>
      )}
    />
  );
}
