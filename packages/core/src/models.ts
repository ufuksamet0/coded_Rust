import type { ProviderConfig } from './config.js';
import { PROVIDER_PRESETS, isProviderConnected } from './providers/presets.js';
import { fetchOpenRouterModels, mapOpenRouterModel } from './providers/openrouter.js';

export interface ModelInfo {
  id: string;
  provider: string;
  label: string;
  contextWindow: number;
  maxOutput?: number;
  /** Models that are good at tool use and agentic editing. */
  recommended?: boolean;
  /** Local models usually run on the user's machine. */
  local?: boolean;
}

/**
 * A curated catalog for the picker. Arbitrary model ids are still accepted —
 * this only powers discovery and context-budget defaults. Entries come from the
 * provider presets so the CLI, the desktop app and `coded models` never drift.
 */
export const MODEL_CATALOG: ModelInfo[] = PROVIDER_PRESETS.flatMap((preset) =>
  preset.models.map((entry) => ({
    id: entry.id,
    provider: preset.id,
    label: entry.label,
    contextWindow: entry.contextWindow,
    ...(entry.maxOutput ? { maxOutput: entry.maxOutput } : {}),
    ...(entry.recommended ? { recommended: true } : {}),
    ...(preset.local ? { local: true } : {}),
  })),
);

export interface ParsedModelRef {
  provider: string;
  model: string;
}

export function parseModelRef(ref: string): ParsedModelRef {
  const trimmed = ref.trim();
  const slash = trimmed.indexOf('/');
  if (slash > 0) {
    return { provider: trimmed.slice(0, slash), model: trimmed.slice(slash + 1) };
  }
  // Friendly inference for bare model ids.
  const lower = trimmed.toLowerCase();
  if (lower.startsWith('claude')) return { provider: 'anthropic', model: trimmed };
  if (lower.startsWith('gpt') || lower.startsWith('o1') || lower.startsWith('o3') || lower.startsWith('o4')) {
    return { provider: 'openai', model: trimmed };
  }
  if (lower.startsWith('gemini')) return { provider: 'google', model: trimmed };
  return { provider: 'local', model: trimmed };
}

export function findModel(provider: string, model: string): ModelInfo | undefined {
  return MODEL_CATALOG.find((m) => m.provider === provider && m.id === model);
}

export function contextWindowFor(provider: string, model: string, configured: Record<string, ProviderConfig>): number {
  return findModel(provider, model)?.contextWindow ?? (configured[provider]?.contextWindow as number | undefined) ?? 128_000;
}

export interface ListModelsOptions {
  /**
   * Only return models from providers that are actually connected. The model
   * picker uses this so an unconnected provider's catalog stays hidden.
   */
  connectedOnly?: boolean;
}

export function listModels(
  providers: Record<string, ProviderConfig>,
  options: ListModelsOptions = {},
): ModelInfo[] {
  const extra: ModelInfo[] = [];
  for (const [provider, config] of Object.entries(providers)) {
    for (const id of config.models ?? []) {
      if (!findModel(provider, id)) {
        extra.push({ id, provider, label: id, contextWindow: config.contextWindow ?? 128_000 });
      }
    }
  }
  const all = [...MODEL_CATALOG, ...extra];
  if (!options.connectedOnly) return all;
  return all.filter((entry) => isProviderConnected(entry.provider, providers[entry.provider]));
}

export interface ListModelsAsyncOptions extends ListModelsOptions {
  /** Fetch live model list from OpenRouter API when available. */
  fetchOpenRouter?: boolean;
  /** fetch implementation for testing. */
  fetchImpl?: typeof fetch;
}

/**
 * Async version that can fetch live model catalog from providers like OpenRouter.
 * Falls back to synchronous catalog on error.
 */
export async function listModelsAsync(
  providers: Record<string, ProviderConfig>,
  options: ListModelsAsyncOptions = {},
): Promise<ModelInfo[]> {
  const base = listModels(providers, options);
  const { fetchOpenRouter = true, fetchImpl = fetch } = options;

  // Fetch live OpenRouter models if connected and requested
  if (fetchOpenRouter && providers.openrouter && isProviderConnected('openrouter', providers.openrouter)) {
    try {
      const apiModels = await fetchOpenRouterModels(providers.openrouter, fetchImpl);
      const mapped = apiModels
        .filter((m) => !base.some((b) => b.provider === 'openrouter' && b.id === m.id))
        .map(mapOpenRouterModel)
        .map((m) => ({ ...m, provider: 'openrouter' as const }));
      return [...base, ...mapped];
    } catch {
      // Silently fall back to static catalog
    }
  }
  return base;
}
