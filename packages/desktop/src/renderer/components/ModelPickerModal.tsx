import { useState, useEffect, useMemo } from 'react';
import { api } from '../api';

interface ModelInfo {
  id: string;
  provider: string;
  label: string;
  contextWindow: number;
  maxOutput?: number;
  recommended?: boolean;
  local?: boolean;
}

interface ModelPickerModalProps {
  current: string;
  workspace: string;
  onSelect: (model: string) => void;
  onClose: () => void;
}

export function ModelPickerModal({
  current,
  workspace,
  onSelect,
  onClose,
}: ModelPickerModalProps) {
  const [models, setModels] = useState<Record<string, ModelInfo[]>>({});
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [search, setSearch] = useState('');

  const providerNames = useMemo(() => Object.keys(models), [models]);
  const [activeProvider, setActiveProvider] = useState(() => {
    const fromCurrent = current.split('/')[0];
    if (fromCurrent && models[fromCurrent]) return fromCurrent;
    return providerNames[0] ?? '';
  });

  const filteredModels = useMemo(() => {
    if (!search.trim()) return models;
    const q = search.toLowerCase();
    const filtered: Record<string, ModelInfo[]> = {};
    for (const [provider, providerModels] of Object.entries(models)) {
      const filteredProviderModels = providerModels.filter(
        (m) =>
          m.id.toLowerCase().includes(q) ||
          m.label.toLowerCase().includes(q) ||
          provider.toLowerCase().includes(q) ||
          `${provider}/${m.id}`.toLowerCase().includes(q),
      );
      if (filteredProviderModels.length > 0) {
        filtered[provider] = filteredProviderModels;
      }
    }
    return filtered;
  }, [models, search]);

  const filteredProviderNames = Object.keys(filteredModels);

  useEffect(() => {
    let cancelled = false;
    async function fetchModels() {
      try {
        const list = await api.listModels(workspace);
        if (cancelled) return;
        const grouped: Record<string, ModelInfo[]> = {};
        for (const model of list) {
          if (!grouped[model.provider]) grouped[model.provider] = [];
          grouped[model.provider].push(model);
        }
        setModels(grouped);
        // Auto-select current provider or first available
        const fromCurrent = current.split('/')[0];
        if (fromCurrent && grouped[fromCurrent]) {
          setActiveProvider(fromCurrent);
        } else if (Object.keys(grouped).length > 0) {
          setActiveProvider(Object.keys(grouped)[0]);
        }
      } catch (err) {
        if (!cancelled) setError(err instanceof Error ? err.message : String(err));
      } finally {
        if (!cancelled) setLoading(false);
      }
    }
    fetchModels();
    return () => {
      cancelled = true;
    };
  }, [workspace, current]);

  // Reset active provider if it's no longer in filtered list
  useEffect(() => {
    if (activeProvider && !filteredModels[activeProvider]) {
      setActiveProvider(filteredProviderNames[0] ?? '');
    }
  }, [filteredModels, activeProvider, filteredProviderNames]);

  if (loading) {
    return (
      <div className="modal-overlay" onClick={onClose}>
        <div className="modal model-picker-modal" onClick={(e) => e.stopPropagation()}>
          <div className="modal-body">
            <div className="loading">Sağlayıcı modelleri yükleniyor…</div>
          </div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="modal-overlay" onClick={onClose}>
        <div className="modal model-picker-modal" onClick={(e) => e.stopPropagation()}>
          <div className="modal-body">
            <div className="error">Hata: {error}</div>
          </div>
        </div>
      </div>
    );
  }

  if (providerNames.length === 0) {
    return (
      <div className="modal-overlay" onClick={onClose}>
        <div className="modal model-picker-modal" onClick={(e) => e.stopPropagation()}>
          <div className="modal-header">
            <h3>Model Seç</h3>
            <button className="close-button" onClick={onClose} aria-label="Kapat">
              <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                <line x1="18" y1="6" x2="6" y2="18"></line>
                <line x1="6" y1="6" x2="18" y2="18"></line>
              </svg>
            </button>
          </div>
          <div className="modal-body">
            <div className="empty-state">
              <p>Bağlı sağlayıcı yok.</p>
              <p className="hint">Ayarlar &rarr; Sağlayıcılar menüsünden bir sağlayıcı bağlayın.</p>
            </div>
          </div>
        </div>
      </div>
    );
  }

  const totalFilteredCount = Object.values(filteredModels).reduce((sum, arr) => sum + arr.length, 0);

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal model-picker-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Model Seç</h3>
          <button className="close-button" onClick={onClose} aria-label="Kapat">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18"></line>
              <line x1="6" y1="6" x2="18" y2="18"></line>
            </svg>
          </button>
        </div>
        <div className="modal-body">
          <div className="search-box">
            <svg className="search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <circle cx="11" cy="11" r="8"></circle>
              <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
            </svg>
            <input
              type="text"
              placeholder="Model ara... (ID, isim veya sağlayıcı)"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Escape') {
                  (e.target as HTMLInputElement).blur();
                  setSearch('');
                }
              }}
              autoFocus
            />
            {search && (
              <button className="search-clear" onClick={() => setSearch('')} aria-label="Temizle">
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                  <line x1="18" y1="6" x2="6" y2="18"></line>
                  <line x1="6" y1="6" x2="18" y2="18"></line>
                </svg>
              </button>
            )}
          </div>
          {search && (
            <div className="search-hint">
              {totalFilteredCount} model ({filteredProviderNames.length} sağlayıcı) — {Object.values(models).reduce((s, a) => s + a.length, 0)} toplam
            </div>
          )}
          <div className="provider-tabs" role="tablist">
            {filteredProviderNames.map((provider) => (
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
            {(filteredModels[activeProvider] ?? []).map((model) => (
              <button
                key={model.id}
                className={`model-item ${`${activeProvider}/${model.id}` === current ? 'selected' : ''}`}
                onClick={() => onSelect(`${activeProvider}/${model.id}`)}
              >
                <div className="model-info">
                  <span className="model-label">{model.label}</span>
                  <span className="model-id">
                    {model.id} · {Math.round(model.contextWindow / 1000)}k ctx{model.local ? ' · yerel' : ''}
                  </span>
                </div>
                {model.recommended && <span className="recommended-badge">Önerilen</span>}
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}