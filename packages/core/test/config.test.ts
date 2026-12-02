import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { loadConfig, normalizeProviderType } from '../src/config.js';

let home: string;
let previousHome: string | undefined;

beforeEach(() => {
  home = fs.mkdtempSync(path.join(os.tmpdir(), 'coded-config-'));
  previousHome = process.env.CODED_HOME;
  process.env.CODED_HOME = home;
  delete process.env.CODED_CONFIG;
});

afterEach(() => {
  if (previousHome === undefined) delete process.env.CODED_HOME;
  else process.env.CODED_HOME = previousHome;
  fs.rmSync(home, { recursive: true, force: true });
});

function writeConfig(config: unknown): void {
  fs.writeFileSync(path.join(home, 'config.json'), JSON.stringify(config, null, 2));
}

describe('provider type aliases', () => {
  it('loads a provider whose type is its own id', () => {
    writeConfig({
      model: 'meta/muse-spark-1.2-contributor',
      providers: {
        meta: {
          apiKey: 'test-key',
          type: 'meta',
          baseURL: 'https://api.meta.ai/v1',
        },
      },
    });

    const config = loadConfig({ workspace: home });
    expect(config.providers.meta?.type).toBe('openai');
    expect(config.providers.meta?.baseURL).toBe('https://api.meta.ai/v1');
    expect(config.providers.meta?.apiKey).toBe('test-key');
    expect(config.model).toBe('meta/muse-spark-1.2-contributor');
  });

  it('maps OpenAI-compatible aliases and keeps real protocols', () => {
    expect(normalizeProviderType('meta', 'meta')).toBe('openai');
    expect(normalizeProviderType('openrouter', 'proxy')).toBe('openai');
    expect(normalizeProviderType('ollama', 'local')).toBe('openai');
    expect(normalizeProviderType(undefined, 'openrouter')).toBe('openai');
    expect(normalizeProviderType('anthropic', 'claude-proxy')).toBe('anthropic');
    expect(normalizeProviderType('google', 'gemini-proxy')).toBe('google');
  });

  it('keeps an unknown type loadable so createProvider can name it', () => {
    writeConfig({ providers: { custom: { type: 'grpc', baseURL: 'http://localhost:1234' } } });

    const config = loadConfig({ workspace: home });
    expect(config.providers.custom?.type).toBe('grpc');
  });
});
