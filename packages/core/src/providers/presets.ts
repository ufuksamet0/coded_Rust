import type { ProviderConfig } from '../config.js';

export interface ProviderModel {
  id: string;
  label: string;
  contextWindow: number;
  maxOutput?: number;
  /** Models that are good at tool use and agentic editing. */
  recommended?: boolean;
}

/**
 * Everything the CLI and the desktop app need to list a provider, connect it
 * and offer its models. This file is intentionally free of Node.js imports so
 * the desktop renderer can use it too.
 */
export interface ProviderPreset {
  id: string;
  name: string;
  description: string;
  /** Wire protocol spoken by the runtime. */
  type: 'openai' | 'anthropic' | 'google';
  /** Environment variable consulted for the API key. */
  env?: string;
  /** Default OpenAI-compatible endpoint. */
  baseURL?: string;
  /** Where the user creates an API key. */
  console?: string;
  /** Model picked when the provider is connected for the first time. */
  defaultModel?: string;
  models: ProviderModel[];
  /** Local servers need no API key and stay opt-in. */
  local?: boolean;
}

function model(
  id: string,
  label: string,
  contextWindow: number,
  extra: { maxOutput?: number; recommended?: boolean } = {},
): ProviderModel {
  return { id, label, contextWindow, ...extra };
}

/**
 * The provider catalog shown under `/providers`. Adding an entry here is enough
 * to make it appear in the picker, in `coded models` and in the desktop
 * settings screen.
 */
export const PROVIDER_PRESETS: ProviderPreset[] = [
  {
    id: 'anthropic',
    name: 'Anthropic',
    description: 'Claude Opus, Sonnet ve Haiku',
    type: 'anthropic',
    env: 'ANTHROPIC_API_KEY',
    baseURL: 'https://api.anthropic.com',
    console: 'https://console.anthropic.com/settings/keys',
    defaultModel: 'claude-sonnet-4-5',
    models: [
      model('claude-opus-4-1', 'Claude Opus 4.1', 200_000, { maxOutput: 32_000, recommended: true }),
      model('claude-sonnet-4-5', 'Claude Sonnet 4.5', 200_000, { maxOutput: 32_000, recommended: true }),
      model('claude-haiku-4-5', 'Claude Haiku 4.5', 200_000, { maxOutput: 16_000 }),
      model('claude-3-7-sonnet-latest', 'Claude 3.7 Sonnet', 200_000, { maxOutput: 16_000 }),
      model('claude-3-5-haiku-latest', 'Claude 3.5 Haiku', 200_000, { maxOutput: 8_192 }),
    ],
  },
  {
    id: 'openai',
    name: 'OpenAI',
    description: 'GPT-5, GPT-4.1 ve o-serisi',
    type: 'openai',
    env: 'OPENAI_API_KEY',
    baseURL: 'https://api.openai.com/v1',
    console: 'https://platform.openai.com/api-keys',
    defaultModel: 'gpt-5',
    models: [
      model('gpt-5', 'GPT-5', 400_000, { maxOutput: 32_000, recommended: true }),
      model('gpt-5-codex', 'GPT-5 Codex', 400_000, { maxOutput: 32_000, recommended: true }),
      model('gpt-5-mini', 'GPT-5 mini', 400_000, { maxOutput: 16_000 }),
      model('gpt-4.1', 'GPT-4.1', 1_000_000, { maxOutput: 32_000, recommended: true }),
      model('gpt-4.1-mini', 'GPT-4.1 mini', 1_000_000, { maxOutput: 16_000 }),
      model('o4-mini', 'o4-mini', 200_000, { maxOutput: 16_000 }),
      model('gpt-4o', 'GPT-4o', 128_000, { maxOutput: 16_384 }),
    ],
  },
  {
    id: 'google',
    name: 'Google',
    description: 'Gemini 2.5 Pro ve Flash',
    type: 'google',
    env: 'GEMINI_API_KEY',
    baseURL: 'https://generativelanguage.googleapis.com/v1beta',
    console: 'https://aistudio.google.com/apikey',
    defaultModel: 'gemini-2.5-pro',
    models: [
      model('gemini-2.5-pro', 'Gemini 2.5 Pro', 1_000_000, { maxOutput: 32_000, recommended: true }),
      model('gemini-2.5-flash', 'Gemini 2.5 Flash', 1_000_000, { maxOutput: 16_000 }),
      model('gemini-2.0-flash', 'Gemini 2.0 Flash', 1_000_000, { maxOutput: 8_192 }),
    ],
  },
  {
    id: 'openrouter',
    name: 'OpenRouter',
    description: 'Tek anahtarla Claude, GPT, Gemini, DeepSeek ve daha fazlası',
    type: 'openai',
    env: 'OPENROUTER_API_KEY',
    baseURL: 'https://openrouter.ai/api/v1',
    console: 'https://openrouter.ai/keys',
    defaultModel: 'anthropic/claude-sonnet-4.5',
    models: [
      model('anthropic/claude-sonnet-4.5', 'Claude Sonnet 4.5', 200_000, { maxOutput: 32_000, recommended: true }),
      model('anthropic/claude-opus-4.1', 'Claude Opus 4.1', 200_000, { maxOutput: 32_000 }),
      model('openai/gpt-5', 'GPT-5', 400_000, { maxOutput: 32_000, recommended: true }),
      model('openai/gpt-4.1', 'GPT-4.1', 1_000_000, { maxOutput: 32_000 }),
      model('google/gemini-2.5-pro', 'Gemini 2.5 Pro', 1_000_000, { maxOutput: 32_000 }),
      model('deepseek/deepseek-chat-v3.1', 'DeepSeek V3.1', 128_000, { maxOutput: 16_000 }),
      model('qwen/qwen3-coder', 'Qwen3 Coder', 262_144, { maxOutput: 32_000, recommended: true }),
      model('x-ai/grok-code-fast-1', 'Grok Code Fast 1', 256_000, { maxOutput: 32_000 }),
      model('moonshotai/kimi-k2', 'Kimi K2', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'meta',
    name: 'Meta',
    description: 'Muse Spark, Ember ve Wonder',
    type: 'openai',
    env: 'META_API_KEY',
    baseURL: 'https://api.meta.ai/v1',
    defaultModel: 'muse-spark-1.2-contributor',
    models: [
      model('muse-spark-1.3-contributor', 'Muse Spark 1.3 Contributor', 128_000, { recommended: true }),
      model('muse-spark-1.3', 'Muse Spark 1.3', 128_000),
      model('muse-spark-1.2-contributor', 'Muse Spark 1.2 Contributor', 128_000),
      model('muse-spark-1.2', 'Muse Spark 1.2', 128_000),
      model('muse-spark-1.1', 'Muse Spark 1.1', 128_000),
      model('muse-ember-1.0', 'Muse Ember 1.0', 128_000),
      model('muse-wonder-1.0', 'Muse Wonder 1.0', 128_000),
    ],
  },
  {
    id: 'deepseek',
    name: 'DeepSeek',
    description: 'DeepSeek Chat ve Reasoner',
    type: 'openai',
    env: 'DEEPSEEK_API_KEY',
    baseURL: 'https://api.deepseek.com/v1',
    console: 'https://platform.deepseek.com/api_keys',
    defaultModel: 'deepseek-chat',
    models: [
      model('deepseek-chat', 'DeepSeek Chat', 128_000, { maxOutput: 16_000, recommended: true }),
      model('deepseek-reasoner', 'DeepSeek Reasoner', 128_000, { maxOutput: 32_000 }),
    ],
  },
  {
    id: 'xai',
    name: 'xAI',
    description: 'Grok 4, Grok 3 ve Grok Code',
    type: 'openai',
    env: 'XAI_API_KEY',
    baseURL: 'https://api.x.ai/v1',
    console: 'https://console.x.ai',
    defaultModel: 'grok-code-fast-1',
    models: [
      model('grok-4', 'Grok 4', 256_000, { maxOutput: 32_000, recommended: true }),
      model('grok-3', 'Grok 3', 131_072, { maxOutput: 16_000 }),
      model('grok-code-fast-1', 'Grok Code Fast 1', 256_000, { maxOutput: 32_000, recommended: true }),
    ],
  },
  {
    id: 'groq',
    name: 'Groq',
    description: 'LPU üzerinde hızlı Llama, Qwen ve Kimi',
    type: 'openai',
    env: 'GROQ_API_KEY',
    baseURL: 'https://api.groq.com/openai/v1',
    console: 'https://console.groq.com/keys',
    defaultModel: 'llama-3.3-70b-versatile',
    models: [
      model('llama-3.3-70b-versatile', 'Llama 3.3 70B', 131_072, { maxOutput: 32_768, recommended: true }),
      model('llama-3.1-8b-instant', 'Llama 3.1 8B', 131_072, { maxOutput: 8_192 }),
      model('openai/gpt-oss-120b', 'GPT-OSS 120B', 131_072, { maxOutput: 32_768, recommended: true }),
      model('moonshotai/kimi-k2-instruct', 'Kimi K2 Instruct', 131_072, { maxOutput: 16_384 }),
      model('qwen/qwen3-32b', 'Qwen3 32B', 131_072, { maxOutput: 16_384 }),
    ],
  },
  {
    id: 'mistral',
    name: 'Mistral',
    description: 'Mistral Large, Codestral ve Devstral',
    type: 'openai',
    env: 'MISTRAL_API_KEY',
    baseURL: 'https://api.mistral.ai/v1',
    console: 'https://console.mistral.ai/api-keys',
    defaultModel: 'devstral-medium-latest',
    models: [
      model('mistral-large-latest', 'Mistral Large', 131_072, { maxOutput: 32_000, recommended: true }),
      model('mistral-medium-latest', 'Mistral Medium', 131_072, { maxOutput: 32_000 }),
      model('codestral-latest', 'Codestral', 256_000, { maxOutput: 32_000, recommended: true }),
      model('devstral-medium-latest', 'Devstral Medium', 131_072, { maxOutput: 32_000, recommended: true }),
    ],
  },
  {
    id: 'together',
    name: 'Together AI',
    description: 'Açık modeller için barındırılan uç nokta',
    type: 'openai',
    env: 'TOGETHER_API_KEY',
    baseURL: 'https://api.together.xyz/v1',
    console: 'https://api.together.ai/settings/api-keys',
    defaultModel: 'Qwen/Qwen3-Coder-480B-A35B-Instruct',
    models: [
      model('Qwen/Qwen3-Coder-480B-A35B-Instruct', 'Qwen3 Coder 480B', 262_144, { maxOutput: 32_000, recommended: true }),
      model('deepseek-ai/DeepSeek-V3', 'DeepSeek V3', 131_072, { maxOutput: 16_000 }),
      model('meta-llama/Llama-3.3-70B-Instruct-Turbo', 'Llama 3.3 70B Turbo', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'cerebras',
    name: 'Cerebras',
    description: 'Wafer ölçeğinde hızlı çıkarım',
    type: 'openai',
    env: 'CEREBRAS_API_KEY',
    baseURL: 'https://api.cerebras.ai/v1',
    console: 'https://cloud.cerebras.ai',
    defaultModel: 'llama-3.3-70b',
    models: [
      model('llama-3.3-70b', 'Llama 3.3 70B', 131_072, { maxOutput: 32_768, recommended: true }),
      model('qwen-3-32b', 'Qwen3 32B', 131_072, { maxOutput: 32_768 }),
      model('gpt-oss-120b', 'GPT-OSS 120B', 131_072, { maxOutput: 32_768, recommended: true }),
    ],
  },
  {
    id: 'fireworks',
    name: 'Fireworks',
    description: 'Açık modeller için hızlı çıkarım',
    type: 'openai',
    env: 'FIREWORKS_API_KEY',
    baseURL: 'https://api.fireworks.ai/inference/v1',
    console: 'https://fireworks.ai/account/api-keys',
    defaultModel: 'accounts/fireworks/models/deepseek-v3',
    models: [
      model('accounts/fireworks/models/deepseek-v3', 'DeepSeek V3', 131_072, { maxOutput: 16_000, recommended: true }),
      model('accounts/fireworks/models/llama-v3p3-70b-instruct', 'Llama 3.3 70B', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'perplexity',
    name: 'Perplexity',
    description: 'Web araması destekli Sonar modelleri',
    type: 'openai',
    env: 'PERPLEXITY_API_KEY',
    baseURL: 'https://api.perplexity.ai',
    console: 'https://www.perplexity.ai/settings/api',
    defaultModel: 'sonar-pro',
    models: [
      model('sonar-pro', 'Sonar Pro', 200_000, { maxOutput: 8_192, recommended: true }),
      model('sonar-reasoning-pro', 'Sonar Reasoning Pro', 128_000, { maxOutput: 8_192 }),
    ],
  },
  {
    id: 'cohere',
    name: 'Cohere',
    description: 'Command A ve Command R+',
    type: 'openai',
    env: 'COHERE_API_KEY',
    baseURL: 'https://api.cohere.ai/compatibility/v1',
    console: 'https://dashboard.cohere.com/api-keys',
    defaultModel: 'command-a-03-2025',
    models: [
      model('command-a-03-2025', 'Command A', 256_000, { maxOutput: 8_192, recommended: true }),
      model('command-r-plus-08-2024', 'Command R+', 128_000, { maxOutput: 4_096 }),
    ],
  },
  {
    id: 'moonshot',
    name: 'Moonshot',
    description: 'Kimi K2 ve uzun bağlam modelleri',
    type: 'openai',
    env: 'MOONSHOT_API_KEY',
    baseURL: 'https://api.moonshot.ai/v1',
    console: 'https://platform.moonshot.ai/console/api-keys',
    defaultModel: 'kimi-k2-0711-preview',
    models: [
      model('kimi-k2-0711-preview', 'Kimi K2', 131_072, { maxOutput: 16_000, recommended: true }),
      model('moonshot-v1-128k', 'Moonshot 128K', 131_072, { maxOutput: 8_192 }),
    ],
  },
  {
    id: 'zai',
    name: 'Z.ai',
    description: 'GLM-4.6 ve GLM-4.5',
    type: 'openai',
    env: 'ZAI_API_KEY',
    baseURL: 'https://api.z.ai/api/paas/v4',
    console: 'https://z.ai/manage-apikey/apikey-list',
    defaultModel: 'glm-4.6',
    models: [
      model('glm-4.6', 'GLM-4.6', 200_000, { maxOutput: 32_000, recommended: true }),
      model('glm-4.5', 'GLM-4.5', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'dashscope',
    name: 'Alibaba / Qwen',
    description: 'DashScope üzerinde Qwen3 Coder ve Qwen Max',
    type: 'openai',
    env: 'DASHSCOPE_API_KEY',
    baseURL: 'https://dashscope-intl.aliyuncs.com/compatible-mode/v1',
    console: 'https://bailian.console.alibabacloud.com',
    defaultModel: 'qwen3-coder-plus',
    models: [
      model('qwen3-coder-plus', 'Qwen3 Coder Plus', 262_144, { maxOutput: 32_000, recommended: true }),
      model('qwen-max', 'Qwen Max', 131_072, { maxOutput: 8_192 }),
    ],
  },
  {
    id: 'ai21',
    name: 'AI21',
    description: 'Jamba uzun bağlam modelleri',
    type: 'openai',
    env: 'AI21_API_KEY',
    baseURL: 'https://api.ai21.com/studio/v1',
    console: 'https://studio.ai21.com/account/api-key',
    defaultModel: 'jamba-large-1.7',
    models: [
      model('jamba-large-1.7', 'Jamba Large 1.7', 256_000, { maxOutput: 8_192, recommended: true }),
      model('jamba-mini-1.7', 'Jamba Mini 1.7', 256_000, { maxOutput: 8_192 }),
    ],
  },
  {
    id: 'sambanova',
    name: 'SambaNova',
    description: 'Llama ve DeepSeek için hızlı uç nokta',
    type: 'openai',
    env: 'SAMBANOVA_API_KEY',
    baseURL: 'https://api.sambanova.ai/v1',
    console: 'https://cloud.sambanova.ai/apis',
    defaultModel: 'Meta-Llama-3.3-70B-Instruct',
    models: [
      model('Meta-Llama-3.3-70B-Instruct', 'Llama 3.3 70B', 131_072, { maxOutput: 16_000, recommended: true }),
      model('DeepSeek-R1', 'DeepSeek R1', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'nebius',
    name: 'Nebius',
    description: 'Qwen3 ve DeepSeek için Avrupa uç noktası',
    type: 'openai',
    env: 'NEBIUS_API_KEY',
    baseURL: 'https://api.studio.nebius.ai/v1',
    console: 'https://studio.nebius.ai/settings/api-keys',
    defaultModel: 'Qwen/Qwen3-235B-A22B',
    models: [
      model('Qwen/Qwen3-235B-A22B', 'Qwen3 235B', 262_144, { maxOutput: 32_000, recommended: true }),
      model('deepseek-ai/DeepSeek-V3-0324', 'DeepSeek V3', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'novita',
    name: 'Novita',
    description: 'DeepSeek ve Qwen için barındırılan uç nokta',
    type: 'openai',
    env: 'NOVITA_API_KEY',
    baseURL: 'https://api.novita.ai/v3/openai',
    console: 'https://novita.ai/settings/key-management',
    defaultModel: 'deepseek/deepseek-v3.1',
    models: [
      model('deepseek/deepseek-v3.1', 'DeepSeek V3.1', 128_000, { maxOutput: 16_000, recommended: true }),
      model('qwen/qwen3-coder-480b-a35b-instruct', 'Qwen3 Coder 480B', 262_144, { maxOutput: 32_000 }),
    ],
  },
  {
    id: 'hyperbolic',
    name: 'Hyperbolic',
    description: 'Açık modeller için dağıtık çıkarım',
    type: 'openai',
    env: 'HYPERBOLIC_API_KEY',
    baseURL: 'https://api.hyperbolic.xyz/v1',
    console: 'https://app.hyperbolic.xyz/settings',
    defaultModel: 'Qwen/Qwen3-Coder-480B-A35B-Instruct',
    models: [
      model('Qwen/Qwen3-Coder-480B-A35B-Instruct', 'Qwen3 Coder 480B', 262_144, { maxOutput: 32_000, recommended: true }),
      model('deepseek-ai/DeepSeek-V3', 'DeepSeek V3', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'nvidia',
    name: 'NVIDIA',
    description: 'NIM üzerinde Nemotron ve DeepSeek',
    type: 'openai',
    env: 'NVIDIA_API_KEY',
    baseURL: 'https://integrate.api.nvidia.com/v1',
    console: 'https://build.nvidia.com',
    defaultModel: 'nvidia/llama-3.3-nemotron-super-49b-v1.5',
    models: [
      model('nvidia/llama-3.3-nemotron-super-49b-v1.5', 'Nemotron Super 49B', 131_072, { maxOutput: 16_000, recommended: true }),
      model('deepseek-ai/deepseek-r1', 'DeepSeek R1', 131_072, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'github',
    name: 'GitHub Models',
    description: 'GitHub tokenı ile GPT, Llama ve daha fazlası',
    type: 'openai',
    env: 'GITHUB_TOKEN',
    baseURL: 'https://models.github.ai/inference',
    console: 'https://github.com/settings/tokens',
    defaultModel: 'openai/gpt-4.1',
    models: [
      model('openai/gpt-4.1', 'GPT-4.1', 1_000_000, { maxOutput: 32_000, recommended: true }),
      model('meta/Llama-4-Maverick-17B-128E-Instruct-FP8', 'Llama 4 Maverick', 128_000, { maxOutput: 16_000 }),
    ],
  },
  {
    id: 'local',
    name: 'Yerel / Ollama',
    description: 'Makinenizdeki OpenAI uyumlu sunucu',
    type: 'openai',
    env: 'OLLAMA_HOST',
    baseURL: 'http://127.0.0.1:11434/v1',
    defaultModel: 'qwen2.5-coder:7b',
    local: true,
    models: [
      model('qwen2.5-coder:32b', 'Qwen2.5 Coder 32B', 32_768, { recommended: true }),
      model('qwen2.5-coder:7b', 'Qwen2.5 Coder 7B', 32_768),
      model('llama3.3:70b', 'Llama 3.3 70B', 131_072),
      model('deepseek-coder-v2:16b', 'DeepSeek Coder V2 16B', 131_072),
    ],
  },
];

const PRESET_INDEX = new Map(PROVIDER_PRESETS.map((preset) => [preset.id, preset]));

export function providerPreset(id: string): ProviderPreset | undefined {
  return PRESET_INDEX.get(id);
}

/** `true` for loopback and RFC1918-style local endpoints. */
export function isLocalEndpoint(baseURL: string | undefined): boolean {
  return Boolean(baseURL && /^(https?:\/\/)?(127\.0\.0\.1|localhost|0\.0\.0\.0|\[::1\])(:|\/|$)/i.test(baseURL));
}

/**
 * A provider is connected when it has a key, or when a local server was
 * explicitly enabled. A local preset's default URL alone does not count —
 * otherwise every install would pretend Ollama is running.
 */
export function isProviderConnected(
  id: string,
  provider: ProviderConfig | undefined,
): boolean {
  if (!provider) return false;
  if (provider.enabled === false) return false;
  if (provider.apiKey) return true;
  if (provider.enabled === true) return Boolean(provider.baseURL);
  const preset = providerPreset(id);
  if (preset?.local && provider.baseURL && provider.baseURL !== preset.baseURL) return true;
  return false;
}

export function connectedProviderIds(
  providers: Record<string, ProviderConfig>,
): string[] {
  return Object.entries(providers)
    .filter(([id, provider]) => isProviderConnected(id, provider))
    .map(([id]) => id);
}

/** Provider defaults derived from a preset, used for `DEFAULT_PROVIDERS`. */
export function providerDefaultConfig(preset: ProviderPreset): {
  type: ProviderPreset['type'];
  apiKey?: string;
  baseURL?: string;
} {
  return {
    type: preset.type,
    ...(preset.env ? { apiKey: `env:${preset.env}` } : {}),
    ...(preset.baseURL ? { baseURL: preset.baseURL } : {}),
  };
}
