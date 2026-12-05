import fs from 'node:fs';
import { join } from 'node:path';
import { configDir } from '@coded/core/utils/paths.js';

export function globalConfigPath(): string {
  return join(configDir(), 'config.json');
}

export function readGlobalConfig(): Record<string, unknown> {
  try {
    const raw = fs.readFileSync(globalConfigPath(), 'utf8');
    const parsed = JSON.parse(raw) as unknown;
    return parsed && typeof parsed === 'object' && !Array.isArray(parsed)
      ? (parsed as Record<string, unknown>)
      : {};
  } catch {
    return {};
  }
}

export function writeGlobalConfig(config: Record<string, unknown>): void {
  const file = globalConfigPath();
  fs.mkdirSync(configDir(), { recursive: true });
  const temporary = `${file}.tmp`;
  fs.writeFileSync(temporary, `${JSON.stringify(config, null, 2)}\n`, { encoding: 'utf8', mode: 0o600 });
  fs.renameSync(temporary, file);
  try {
    fs.chmodSync(file, 0o600);
  } catch {
    // Best effort on platforms without POSIX modes.
  }
}

export function saveProviderConfig(
  providerId: string,
  setup: { apiKey?: string; baseURL?: string; enabled?: boolean },
): Record<string, unknown> {
  if (!providerId || !/^[a-zA-Z0-9_-]+$/.test(providerId)) throw new Error('Invalid provider id.');
  const config = readGlobalConfig();
  const providers = (config.providers as Record<string, Record<string, unknown>> | undefined) ?? {};
  const existing = providers[providerId] ?? {};
  const next: Record<string, unknown> = {
    ...existing,
    ...(setup.apiKey ? { apiKey: setup.apiKey } : {}),
    ...(setup.baseURL ? { baseURL: setup.baseURL } : {}),
    ...(setup.enabled !== undefined ? { enabled: setup.enabled } : {}),
  };
  // Disconnect: enabled=false removes the key
  if (setup.enabled === false) {
    delete next.apiKey;
  }
  providers[providerId] = next;
  config.providers = providers;
  writeGlobalConfig(config);
  return config;
}

export function saveThemeConfig(theme: 'dark' | 'light'): Record<string, unknown> {
  if (theme !== 'dark' && theme !== 'light') throw new Error('Invalid theme.');
  const config = readGlobalConfig();
  config.ui = { ...((config.ui as Record<string, unknown> | undefined) ?? {}), theme };
  writeGlobalConfig(config);
  return config;
}
