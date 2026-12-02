import { useState } from 'react';

interface ModelPickerModalProps {
  config: any;
  current: string;
  onSelect: (model: string) => void;
  onClose: () => void;
}

interface CatalogEntry {
  id: string;
  provider: string;
  label: string;
  recommended?: boolean;
  local?: boolean;
  contextWindow: number;
}

// Kept in sync with MODEL_CATALOG in packages/core/src/models.ts.
const CATALOG: CatalogEntry[] = [
  { id: 'claude-opus-4-1', provider: 'anthropic', label: 'Claude Opus 4.1', recommended: true, contextWindow: 200_000 },
  { id: 'claude-sonnet-4-5', provider: 'anthropic', label: 'Claude Sonnet 4.5', recommended: true, contextWindow: 200_000 },
  { id: 'claude-haiku-4-5', provider: 'anthropic', label: 'Claude Haiku 4.5', contextWindow: 200_000 },
  { id: 'claude-3-7-sonnet-latest', provider: 'anthropic', label: 'Claude 3.7 Sonnet', contextWindow: 200_000 },
  { id: 'claude-3-5-haiku-latest', provider: 'anthropic', label: 'Claude 3.5 Haiku', contextWindow: 200_000 },
  { id: 'gpt-5', provider: 'openai', label: 'GPT-5', recommended: true, contextWindow: 400_000 },
  { id: 'gpt-5-mini', provider: 'openai', label: 'GPT-5 mini', contextWindow: 400_000 },
  { id: 'gpt-4.1', provider: 'openai', label: 'GPT-4.1', recommended: true, contextWindow: 1_000_000 },
  { id: 'gpt-4.1-mini', provider: 'openai', label: 'GPT-4.1 mini', contextWindow: 1_000_000 },
  { id: 'o4-mini', provider: 'openai', label: 'o4-mini', contextWindow: 200_000 },
  { id: 'gpt-4o', provider: 'openai', label: 'GPT-4o', contextWindow: 128_000 },
  { id: 'gemini-2.5-pro', provider: 'google', label: 'Gemini 2.5 Pro', recommended: true, contextWindow: 1_000_000 },
  { id: 'gemini-2.5-flash', provider: 'google', label: 'Gemini 2.5 Flash', contextWindow: 1_000_000 },
  { id: 'muse-spark-1.3-contributor', provider: 'meta', label: 'Muse Spark 1.3 Contributor', recommended: true, contextWindow: 128_000 },
  { id: 'muse-spark-1.3', provider: 'meta', label: 'Muse Spark 1.3', contextWindow: 128_000 },
  { id: 'muse-spark-1.2-contributor', provider: 'meta', label: 'Muse Spark 1.2 Contributor', contextWindow: 128_000 },
  { id: 'muse-spark-1.2', provider: 'meta', label: 'Muse Spark 1.2', contextWindow: 128_000 },
  { id: 'muse-spark-1.1', provider: 'meta', label: 'Muse Spark 1.1', contextWindow: 128_000 },
  { id: 'muse-ember-1.0', provider: 'meta', label: 'Muse Ember 1.0', contextWindow: 128_000 },
  { id: 'muse-wonder-1.0', provider: 'meta', label: 'Muse Wonder 1.0', contextWindow: 128_000 },
  { id: 'gemini-2.0-flash', provider: 'google', label: 'Gemini 2.0 Flash', contextWindow: 1_000_000 },
  { id: 'anthropic/claude-sonnet-4.5', provider: 'openrouter', label: 'Claude Sonnet 4.5', recommended: true, contextWindow: 200_000 },
  { id: 'anthropic/claude-opus-4.1', provider: 'openrouter', label: 'Claude Opus 4.1', contextWindow: 200_000 },
  { id: 'openai/gpt-5', provider: 'openrouter', label: 'GPT-5', recommended: true, contextWindow: 400_000 },
  { id: 'openai/gpt-4.1', provider: 'openrouter', label: 'GPT-4.1', contextWindow: 1_000_000 },
  { id: 'google/gemini-2.5-pro', provider: 'openrouter', label: 'Gemini 2.5 Pro', contextWindow: 1_000_000 },
  { id: 'deepseek/deepseek-chat-v3.1', provider: 'openrouter', label: 'DeepSeek V3.1', contextWindow: 128_000 },
  { id: 'qwen/qwen3-coder', provider: 'openrouter', label: 'Qwen3 Coder', recommended: true, contextWindow: 262_144 },
  { id: 'x-ai/grok-code-fast-1', provider: 'openrouter', label: 'Grok Code Fast 1', contextWindow: 256_000 },
  { id: 'moonshotai/kimi-k2', provider: 'openrouter', label: 'Kimi K2', contextWindow: 131_072 },
  { id: 'qwen2.5-coder:32b', provider: 'local', label: 'Qwen2.5 Coder 32B', local: true, contextWindow: 32_768 },
  { id: 'qwen2.5-coder:7b', provider: 'local', label: 'Qwen2.5 Coder 7B', local: true, contextWindow: 32_768 },
  { id: 'llama3.3:70b', provider: 'local', label: 'Llama 3.3 70B', local: true, contextWindow: 131_072 },
  { id: 'deepseek-coder-v2:16b', provider: 'local', label: 'DeepSeek Coder V2 16B', local: true, contextWindow: 131_072 },
];

export function ModelPickerModal({ config, current, onSelect, onClose }: ModelPickerModalProps) {
  const [providers] = useState(() => {
    const grouped: Record<string, CatalogEntry[]> = {};
    for (const model of CATALOG) {
      if (!config?.providers?.[model.provider]) continue;
      if (!grouped[model.provider]) grouped[model.provider] = [];
      grouped[model.provider].push(model);
    }
    return grouped;
  });

  const providerNames = Object.keys(providers);
  const [activeProvider, setActiveProvider] = useState(() => {
    const fromCurrent = current.split('/')[0];
    if (fromCurrent && providers[fromCurrent]) return fromCurrent;
    return providerNames[0] ?? '';
  });

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal model-picker-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Select Model</h3>
          <button className="close-button" onClick={onClose} aria-label="Close">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18"></line>
              <line x1="6" y1="6" x2="18" y2="18"></line>
            </svg>
          </button>
        </div>
        <div className="modal-body">
          <div className="provider-tabs" role="tablist">
            {providerNames.map((provider) => (
              <button
                key={provider}
                role="tab"
                aria-selected={provider === activeProvider}
                className={`provider-tab ${provider === activeProvider ? 'active' : ''}`}
                onClick={() => setActiveProvider(provider)}
              >
                {provider.charAt(0).toUpperCase() + provider.slice(1)}
              </button>
            ))}
          </div>
          <div className="model-list">
            {(providers[activeProvider] ?? []).map((model) => (
              <button
                key={model.id}
                className={`model-item ${`${activeProvider}/${model.id}` === current ? 'selected' : ''}`}
                onClick={() => onSelect(`${activeProvider}/${model.id}`)}
              >
                <div className="model-info">
                  <span className="model-label">{model.label}</span>
                  <span className="model-id">
                    {model.id} · {Math.round(model.contextWindow / 1000)}k ctx{model.local ? ' · local' : ''}
                  </span>
                </div>
                {model.recommended && <span className="recommended-badge">Recommended</span>}
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
