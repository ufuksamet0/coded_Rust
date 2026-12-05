import { describe, expect, it } from 'vitest';
import { loadConfig } from '../src/config.js';
import { MODEL_CATALOG, listModels } from '../src/models.js';
import { createProvider, providerEnv } from '../src/providers/index.js';
import {
  PROVIDER_PRESETS,
  connectedProviderIds,
  isProviderConnected,
  providerPreset,
} from '../src/providers/presets.js';

describe('provider presets', () => {
  it('ships a broad catalog with unique ids', () => {
    expect(PROVIDER_PRESETS.length).toBeGreaterThanOrEqual(20);
    const ids = new Set(PROVIDER_PRESETS.map((preset) => preset.id));
    expect(ids.size).toBe(PROVIDER_PRESETS.length);

    for (const id of [
      'anthropic',
      'openai',
      'google',
      'openrouter',
      'meta',
      'deepseek',
      'xai',
      'groq',
      'mistral',
      'together',
      'cerebras',
      'fireworks',
      'perplexity',
      'cohere',
      'moonshot',
      'ai21',
      'sambanova',
      'nebius',
      'novita',
      'hyperbolic',
      'nvidia',
      'github',
      'local',
    ]) {
      expect(ids.has(id), `missing provider ${id}`).toBe(true);
    }
  });

  it('keeps the model catalog and the presets in sync', () => {
    for (const preset of PROVIDER_PRESETS) {
      expect(preset.models.length).toBeGreaterThan(0);
      if (preset.defaultModel) {
        expect(
          preset.models.some((entry) => entry.id === preset.defaultModel),
          `${preset.id} default model ${preset.defaultModel}`,
        ).toBe(true);
      }
      for (const entry of preset.models) {
        expect(MODEL_CATALOG).toContainEqual(
          expect.objectContaining({ id: entry.id, provider: preset.id }),
        );
      }
    }
  });

  it('registers every preset with its wire type and endpoint', () => {
    const config = loadConfig({ workspace: process.cwd(), skipFiles: true });
    for (const preset of PROVIDER_PRESETS) {
      expect(config.providers[preset.id]?.type).toBe(preset.type);
      expect(config.providers[preset.id]?.baseURL).toBe(preset.baseURL);
    }
  });
});

describe('provider connections', () => {
  it('counts a key as connected and an explicit disable as disconnected', () => {
    expect(isProviderConnected('anthropic', { apiKey: 'sk-ant-test' })).toBe(true);
    expect(isProviderConnected('anthropic', { apiKey: undefined, enabled: false })).toBe(false);
    expect(isProviderConnected('anthropic', { enabled: false, apiKey: 'sk-ant-test' })).toBe(false);
    expect(isProviderConnected('missing', undefined)).toBe(false);
  });

  it('requires explicit opt-in for local servers', () => {
    const preset = providerPreset('local');
    expect(preset?.baseURL).toBe('http://127.0.0.1:11434/v1');

    expect(isProviderConnected('local', { baseURL: preset?.baseURL })).toBe(false);
    expect(isProviderConnected('local', { baseURL: preset?.baseURL, enabled: true })).toBe(true);
    // A custom endpoint is a clear signal that the user configured it.
    expect(isProviderConnected('local', { baseURL: 'http://192.168.1.40:11434/v1' })).toBe(true);
  });

  it('lists only models from connected providers', () => {
    const providers = {
      openrouter: { type: 'openai', apiKey: 'sk-or-test', baseURL: 'https://openrouter.ai/api/v1' },
      anthropic: { type: 'anthropic', baseURL: 'https://api.anthropic.com' },
    };

    expect(connectedProviderIds(providers)).toEqual(['openrouter']);

    const visible = listModels(providers, { connectedOnly: true });
    expect(visible.length).toBeGreaterThan(0);
    expect(visible.every((entry) => entry.provider === 'openrouter')).toBe(true);
    expect(visible.some((entry) => entry.provider === 'anthropic')).toBe(false);

    const all = listModels(providers);
    expect(all.some((entry) => entry.provider === 'anthropic')).toBe(true);
  });

  it('names the provider environment variable in auth errors', () => {
    expect(providerEnv('github')).toBe('GITHUB_TOKEN');
    expect(() =>
      createProvider('github', { type: 'openai', baseURL: 'https://models.github.ai/inference' }),
    ).toThrowError(/GITHUB_TOKEN/);

    // Local endpoints need no key.
    expect(() =>
      createProvider('local', { type: 'openai', baseURL: 'http://127.0.0.1:11434/v1' }),
    ).not.toThrow();
  });
});
