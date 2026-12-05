import type { ProviderConfig } from '../config.js';
import { CodedError, errorMessage } from '../errors.js';
import { assertOk, trimBaseUrl } from './http.js';

interface OpenRouterModel {
  id: string;
  name: string;
  description: string;
  pricing: {
    prompt: string;
    completion: string;
  };
  context_length: number;
  architecture: {
    modality: string;
    tokenizer: string;
    instruct_type: string | null;
  };
  top_provider: {
    context_length: number;
    max_completion_tokens: number;
  } | null;
  per_request_limits: unknown;
}

interface OpenRouterModelsResponse {
  data: OpenRouterModel[];
}

let modelsCache: { data: OpenRouterModel[]; fetchedAt: number } | null = null;
const CACHE_TTL_MS = 60 * 60 * 1000; // 1 hour

export async function fetchOpenRouterModels(
  config: ProviderConfig,
  fetchImpl: typeof fetch = fetch,
  forceRefresh = false,
): Promise<OpenRouterModel[]> {
  const baseURL = trimBaseUrl(config.baseURL, 'https://openrouter.ai/api/v1');
  const now = Date.now();

  if (!forceRefresh && modelsCache && now - modelsCache.fetchedAt < CACHE_TTL_MS) {
    return modelsCache.data;
  }

  const headers: Record<string, string> = {
    'content-type': 'application/json',
  };
  if (config.apiKey) headers.authorization = `Bearer ${config.apiKey}`;

  try {
    const response = await fetchImpl(`${baseURL}/models`, {
      method: 'GET',
      headers,
      signal: AbortSignal.timeout(15_000),
    });

    await assertOk(response, 'OpenRouter');
    const json = (await response.json()) as OpenRouterModelsResponse;
    modelsCache = { data: json.data, fetchedAt: now };
    return json.data;
  } catch (error) {
    if (modelsCache) {
      // Return stale cache on network error
      return modelsCache.data;
    }
    throw new CodedError(
      `OpenRouter model listesi alınamadı: ${errorMessage(error)}`,
      'network',
      error,
    );
  }
}

export function mapOpenRouterModel(apiModel: OpenRouterModel): {
  id: string;
  label: string;
  contextWindow: number;
  maxOutput?: number;
  recommended?: boolean;
} {
  const contextWindow = apiModel.top_provider?.context_length ?? apiModel.context_length;
  const maxOutput = apiModel.top_provider?.max_completion_tokens ?? undefined;

  // Heuristic: models good for coding/agentic work
  const codingKeywords = ['coder', 'code', 'coding', 'instruct', 'chat'];
  const idLower = apiModel.id.toLowerCase();
  const recommended = codingKeywords.some((kw) => idLower.includes(kw)) ||
    idLower.includes('sonnet') || idLower.includes('opus') || idLower.includes('gpt-4') || idLower.includes('gpt-5');

  return {
    id: apiModel.id,
    label: apiModel.name,
    contextWindow: contextWindow ?? 128_000,
    maxOutput,
    recommended,
  };
}

export function clearOpenRouterModelsCache(): void {
  modelsCache = null;
}