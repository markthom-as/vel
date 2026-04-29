import { describe, expect, it } from 'vitest';
import { llmRoutingProfiles } from './SystemProvidersSection';
import type { SettingsData } from '../../types';

describe('llmRoutingProfiles', () => {
  it('surfaces server-detected OpenAI API env-token state without exposing a token', () => {
    const profiles = llmRoutingProfiles({
      llm: {
        models_dir: 'configs/models',
        default_chat_profile_id: 'openai-api',
        fallback_chat_profile_id: null,
        openai_api_env_token_available: true,
        profiles: [
          {
            id: 'openai-api',
            provider: 'openai_api',
            base_url: 'https://api.openai.com/v1',
            model: 'gpt-5.4',
            context_window: 32768,
            enabled: true,
            editable: true,
            has_api_key: true,
            api_key_source: 'env',
          },
        ],
      },
    } as SettingsData);

    expect(profiles).toEqual([
      expect.objectContaining({
        id: 'openai-api',
        hasApiKey: true,
        apiKeySource: 'env',
        isDefault: true,
      }),
    ]);
    expect(JSON.stringify(profiles)).not.toContain('sk-');
  });
});
