import type { IntegrationConnectionData } from '../../types';
import { normalizeSemanticLabelValue } from '../../data/embeddedBridgeAdapter';
import { resolveProviderSemantic } from '../../core/Theme/semanticRegistry';

function normalizeSemanticLabel(value: string | null | undefined): string {
  return normalizeSemanticLabelValue(value ?? '').normalized;
}

export function resolveConnectionTitle(connection: IntegrationConnectionData): string {
  const providerSemantic = resolveProviderSemantic(connection.provider_key);
  const normalizedDisplayName = normalizeSemanticLabel(connection.display_name);
  const normalizedProviderKey = normalizeSemanticLabel(connection.provider_key);
  if (
    normalizedDisplayName.length === 0
    || normalizedDisplayName === 'provider'
    || normalizedDisplayName === 'account'
    || normalizedDisplayName === normalizedProviderKey
  ) {
    return providerSemantic.label;
  }
  return connection.display_name;
}
