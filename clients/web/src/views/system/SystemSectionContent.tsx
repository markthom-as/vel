import type {
  AgentInspectData,
  ClusterBootstrapData,
  ClusterWorkersData,
  IntegrationConnectionData,
  IntegrationsData,
  LinkScopeData,
  LinkedNodeData,
  PairingTokenData,
  SemanticAliasOverridesData,
  SettingsData,
} from '../../types';
import { CoreSettingsDetail } from './SystemCoreSettingsSection';
import { NodePairingDetail } from './SystemNodePairingSection';
import {
  OperationsActivityDetail,
  OperationsRecoveryDetail,
} from './SystemOperationsSections';
import {
  SystemDocumentationDetail,
  OverviewHorizonDetail,
  OverviewTrustDetail,
} from './SystemOverviewSections';
import {
  ControlCapabilitiesDetail,
  ControlProjectsDetail,
  PreferencesAccessibilityDetail,
} from './SystemSupportSections';
import { IntegrationPrimitiveDetail } from './SystemIntegrationPrimitiveSection';
import { IntegrationsAccountsDetail } from './SystemAccountsSection';
import {
  IntegrationsProvidersDetail,
  type IntegrationActionId,
  type IntegrationProviderSummary,
} from './SystemProvidersSection';
import { PreferencesAppearanceDetail } from './SystemPreferencesSection';
import type {
  SystemNavigationTarget,
  SystemSubsectionKey,
} from './systemNavigation';
import { SYSTEM_DOCUMENTATION_ANCHOR } from './systemNavigation';
import systemSurfaceDoc from '../../../../../docs/user/system.md?raw';

function providerNeedsRecovery(provider: IntegrationProviderSummary): boolean {
  const status = provider.status.toLowerCase();
  return status !== 'connected' && status !== 'configured';
}

function visibleBlockers(
  blockers: AgentInspectData['blockers'],
  developerMode: boolean,
) {
  const developerOnlyCodes = new Set([
    'writeback_disabled',
    'no_matching_write_grant',
  ]);
  return developerMode
    ? blockers
    : blockers.filter((blocker) => !developerOnlyCodes.has(blocker.code));
}

export function renderSystemSubsection({
  subsection,
  inspect,
  providers,
  integrations,
  connections,
  clusterBootstrap,
  clusterWorkers,
  linkedNodes,
  projects,
  capabilityGroups,
  settings,
  pendingAction,
  onRunIntegrationAction,
  blockers,
  preferences,
  onTogglePreference,
  onUpdateSemanticAliases,
  onCommitSettingField,
  onUpdateCoreSettings,
  onUpdateSettings,
  developerMode,
  onUpdateLlmSettings,
  onPatchGoogleCalendar,
  onPatchTodoist,
  onStartGoogleAuth,
  pairingLoading,
  pairingError,
  onIssuePairingToken,
  onRedeemPairingToken,
  onRevokeLinkedNode,
  onJumpToTarget,
}: {
  subsection: SystemSubsectionKey;
  inspect: AgentInspectData;
  providers: IntegrationProviderSummary[];
  integrations: IntegrationsData;
  connections: IntegrationConnectionData[];
  clusterBootstrap: ClusterBootstrapData | null;
  clusterWorkers: ClusterWorkersData | null;
  linkedNodes: LinkedNodeData[];
  projects: AgentInspectData['grounding']['projects'];
  capabilityGroups: AgentInspectData['capabilities']['groups'];
  settings: SettingsData | null;
  pendingAction: IntegrationActionId | null;
  onRunIntegrationAction: (actionId: IntegrationActionId) => void | Promise<void>;
  blockers: AgentInspectData['blockers'];
  preferences: {
    denseRows: boolean;
    tabularNumbers: boolean;
    reducedMotion: boolean;
    strongFocus: boolean;
    dockedActionBar: boolean;
    semanticAliases: SemanticAliasOverridesData;
  };
  onTogglePreference: (key: 'denseRows' | 'tabularNumbers' | 'reducedMotion' | 'strongFocus' | 'dockedActionBar') => void;
  onUpdateSemanticAliases: (aliases: SemanticAliasOverridesData) => void | Promise<void>;
  onCommitSettingField: (key: 'node_display_name' | 'timezone' | 'tailscale_base_url' | 'lan_base_url', value: string) => Promise<void>;
  onUpdateCoreSettings: (patch: Record<string, unknown>) => Promise<void>;
  onUpdateSettings: (patch: Record<string, unknown>) => Promise<void>;
  developerMode: boolean;
  onUpdateLlmSettings: (patch: Record<string, unknown>) => Promise<void>;
  onPatchGoogleCalendar: (patch: Record<string, unknown>) => Promise<void>;
  onPatchTodoist: (patch: Record<string, unknown>) => Promise<void>;
  onStartGoogleAuth: () => Promise<void>;
  pairingLoading: boolean;
  pairingError: string | null;
  onIssuePairingToken: (payload: {
    issued_by_node_id: string;
    ttl_seconds?: number;
    scopes: LinkScopeData;
    target_node_id?: string;
    target_node_display_name?: string | null;
    target_base_url?: string | null;
  }) => Promise<PairingTokenData>;
  onRedeemPairingToken: (payload: {
    token_code: string;
    node_id: string;
    node_display_name: string;
    transport_hint?: string | null;
    requested_scopes?: LinkScopeData | null;
    sync_base_url?: string | null;
    tailscale_base_url?: string | null;
    lan_base_url?: string | null;
    localhost_base_url?: string | null;
    public_base_url?: string | null;
  }) => Promise<LinkedNodeData>;
  onRevokeLinkedNode: (nodeId: string) => Promise<LinkedNodeData>;
  onJumpToTarget: (target: SystemNavigationTarget) => void;
}) {
  if (subsection === 'core_settings') {
    return (
      <CoreSettingsDetail
        settings={settings}
        integrations={integrations}
        onCommitSettingField={onCommitSettingField}
        onUpdateCoreSettings={onUpdateCoreSettings}
        onUpdateSettings={onUpdateSettings}
        onPatchTodoist={onPatchTodoist}
        onJumpToTarget={onJumpToTarget}
      />
    );
  }
  if (subsection === 'pairing') {
    return (
      <NodePairingDetail
        loading={pairingLoading}
        error={pairingError}
        clusterBootstrap={clusterBootstrap}
        clusterWorkers={clusterWorkers}
        linkedNodes={linkedNodes}
        settings={settings}
        integrations={integrations}
        onIssuePairingToken={onIssuePairingToken}
        onRedeemPairingToken={onRedeemPairingToken}
        onRevokeLinkedNode={onRevokeLinkedNode}
      />
    );
  }
  if (subsection === 'trust') {
    return (
      <OverviewTrustDetail
        inspect={inspect}
        degradedProviderCount={providers.filter((provider) => provider.status !== 'connected' && provider.configured).length}
        filteredBlockers={visibleBlockers(blockers, developerMode)}
      />
    );
  }
  if (subsection === 'horizon') {
    return <OverviewHorizonDetail inspect={inspect} />;
  }
  if (subsection === 'activity') {
    return <OperationsActivityDetail providers={providers} connectionCount={connections.length} />;
  }
  if (subsection === 'recovery') {
    return (
      <OperationsRecoveryDetail
        recoveryProviders={providers.filter((provider) => providerNeedsRecovery(provider))}
        filteredBlockers={visibleBlockers(blockers, developerMode)}
      />
    );
  }
  if (subsection === 'providers') {
    return (
      <IntegrationsProvidersDetail
        providers={providers}
        settings={settings}
        integrations={integrations}
        pendingAction={pendingAction}
        onRunIntegrationAction={onRunIntegrationAction}
        onUpdateLlmSettings={onUpdateLlmSettings}
        onPatchGoogleCalendar={onPatchGoogleCalendar}
        onPatchTodoist={onPatchTodoist}
        onStartGoogleAuth={onStartGoogleAuth}
      />
    );
  }
  if (subsection === 'accounts') {
    return (
      <IntegrationsAccountsDetail
        connections={connections}
      />
    );
  }
  if (subsection === 'models') {
    return (
      <IntegrationsProvidersDetail
        subsectionKey="models"
        providers={[]}
        settings={settings}
        integrations={integrations}
        pendingAction={pendingAction}
        onRunIntegrationAction={onRunIntegrationAction}
        onUpdateLlmSettings={onUpdateLlmSettings}
        onPatchGoogleCalendar={onPatchGoogleCalendar}
        onPatchTodoist={onPatchTodoist}
        onStartGoogleAuth={onStartGoogleAuth}
        showPostureSummary={false}
      />
    );
  }
  if (subsection === 'sources') {
    return (
      <IntegrationsAccountsDetail
        subsectionKey="sources"
        summaryTitle="All sources"
        summarySubtitle="All linked source accounts across Vel primitives."
        connections={connections}
      />
    );
  }
  if (
    subsection === 'calendar'
    || subsection === 'tasks'
    || subsection === 'messages'
    || subsection === 'calls'
    || subsection === 'media'
    || subsection === 'storage'
    || subsection === 'notes'
    || subsection === 'reminders'
    || subsection === 'transcripts'
    || subsection === 'git'
    || subsection === 'home'
    || subsection === 'user_activity'
  ) {
    return (
      <IntegrationPrimitiveDetail
        subsection={subsection}
        providers={providers}
        settings={settings}
        integrations={integrations}
        connections={connections}
        pendingAction={pendingAction}
        onRunIntegrationAction={onRunIntegrationAction}
        onUpdateLlmSettings={onUpdateLlmSettings}
        onPatchGoogleCalendar={onPatchGoogleCalendar}
        onPatchTodoist={onPatchTodoist}
        onStartGoogleAuth={onStartGoogleAuth}
      />
    );
  }
  if (subsection === 'projects') {
    return (
      <ControlProjectsDetail
        projects={projects}
      />
    );
  }
  if (subsection === 'capabilities') {
    return (
      <ControlCapabilitiesDetail
        capabilityGroups={capabilityGroups}
        blockers={blockers}
        developerMode={developerMode}
      />
    );
  }
  if (subsection === 'appearance') {
    return <PreferencesAppearanceDetail preferences={preferences} onToggle={onTogglePreference} onUpdateSemanticAliases={onUpdateSemanticAliases} />;
  }
  if (subsection === 'accessibility') {
    return (
      <PreferencesAccessibilityDetail
        preferences={preferences}
        onToggle={onTogglePreference}
      />
    );
  }
  if (subsection === 'documentation') {
    return (
      <div id={SYSTEM_DOCUMENTATION_ANCHOR} className="scroll-mt-24">
        <SystemDocumentationDetail doc={systemSurfaceDoc} />
      </div>
    );
  }
  return null;
}
