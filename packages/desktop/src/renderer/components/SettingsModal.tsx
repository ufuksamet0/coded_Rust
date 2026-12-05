import { useState, useEffect, useMemo } from 'react';
import { api } from '../api';
import { PROVIDER_PRESETS, isProviderConnected, connectedProviderIds } from '@coded/core/providers/presets.js';

interface SettingsModalProps {
  config: any;
  onClose: () => void;
  onSaved: () => void;
}

type Tab = 'providers' | 'appearance' | 'advanced';

export function SettingsModal({ config, onClose, onSaved }: SettingsModalProps) {
  const [tab, setTab] = useState<Tab>('providers');
  const [providers, setProviders] = useState<Record<string, { apiKey: string; baseURL: string; enabled: boolean }>>({});
  const [showKeys, setShowKeys] = useState<Record<string, boolean>>({});
  const [theme, setTheme] = useState<'dark' | 'light'>(config?.ui?.theme === 'light' ? 'light' : 'dark');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Sort providers: connected first, then by name
  const sortedPresets = useMemo(() => {
    const connected = new Set(connectedProviderIds(config?.providers || {}));
    return [...PROVIDER_PRESETS].sort((a, b) => {
      const aConnected = connected.has(a.id);
      const bConnected = connected.has(b.id);
      if (aConnected !== bConnected) return bConnected ? 1 : -1;
      return a.name.localeCompare(b.name);
    });
  }, [config?.providers]);

  useEffect(() => {
    const loaded: Record<string, { apiKey: string; baseURL: string; enabled: boolean }> = {};
    for (const [id, provider] of Object.entries(config?.providers || {})) {
      const p = provider as any;
      loaded[id] = {
        apiKey: p.apiKey === 'local' ? '' : (p.apiKey || ''),
        baseURL: p.baseURL || '',
        enabled: p.enabled ?? false,
      };
    }
    // Ensure all presets have an entry
    for (const preset of PROVIDER_PRESETS) {
      if (!loaded[preset.id]) {
        loaded[preset.id] = { apiKey: '', baseURL: preset.baseURL || '', enabled: preset.local ? false : undefined as any };
      }
    }
    setProviders(loaded);
    setTheme(config?.ui?.theme === 'light' ? 'light' : 'dark');
  }, [config]);

  const handleSaveProvider = async (providerId: string, setup: { apiKey?: string; baseURL?: string; enabled?: boolean }) => {
    setSaving(true);
    setError(null);
    try {
      const payload: { apiKey?: string; baseURL?: string } = {};
      if (setup.apiKey) payload.apiKey = setup.apiKey;
      if (setup.baseURL) payload.baseURL = setup.baseURL;
      await api.saveProvider(providerId, payload);
      // Note: enabled flag is handled by saveProvider in CLI, desktop may need separate handling
      onSaved();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSaveTheme = async (next: 'dark' | 'light') => {
    setTheme(next);
    try {
      await api.saveTheme(next);
      document.body.dataset.theme = next;
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const toggleKeyVisibility = (providerId: string) => {
    setShowKeys((prev) => ({ ...prev, [providerId]: !prev[providerId] }));
  };

  const getProviderStatus = (id: string) => {
    const providerConfig = config?.providers?.[id];
    const connected = isProviderConnected(id, providerConfig);
    const preset = PROVIDER_PRESETS.find((p) => p.id === id);
    if (!preset) return { connected: false, type: 'unknown' as const };
    if (connected) return { connected: true, type: 'connected' as const };
    if (preset.local) return { connected: false, type: 'local' as const };
    return { connected: false, type: 'cloud' as const };
  };

  const getStatusLabel = (id: string) => {
    const { connected, type } = getProviderStatus(id);
    if (connected) return { label: 'Bağlı', className: 'status-connected' };
    if (type === 'local') return { label: 'Yerel (bağlı değil)', className: 'status-local' };
    return { label: 'Bağlı değil', className: 'status-disconnected' };
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal settings-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Ayarlar</h3>
          <button className="close-button" onClick={onClose} aria-label="Kapat">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18"></line>
              <line x1="6" y1="6" x2="18" y2="18"></line>
            </svg>
          </button>
        </div>
        <div className="modal-body">
          <div className="settings-tabs" role="tablist">
            {(['providers', 'appearance', 'advanced'] as Tab[]).map((t) => (
              <button
                key={t}
                role="tab"
                aria-selected={tab === t}
                className={`tab ${tab === t ? 'active' : ''}`}
                onClick={() => setTab(t)}
              >
                {t === 'providers' ? 'Sağlayıcılar' : t === 'appearance' ? 'Görünüm' : 'Gelişmiş'}
              </button>
            ))}
          </div>
          {error && <div className="error-message">{error}</div>}
          {tab === 'providers' && (
            <div className="settings-content providers-list">
              {sortedPresets.map((preset) => {
                const provider = providers[preset.id] || { apiKey: '', baseURL: preset.baseURL || '', enabled: false };
                const { label, className } = getStatusLabel(preset.id);
                return (
                  <div key={preset.id} className={`provider-settings ${className}`}>
                    <div className="provider-header">
                      <div className="provider-info">
                        <h4>{preset.name}</h4>
                        <span className="provider-desc">{preset.description}</span>
                      </div>
                      <span className={`provider-status ${className}`}>{label}</span>
                    </div>
                    <div className="provider-fields">
                      {!preset.local && (
                        <div className="setting-row">
                          <label>API Anahtarı</label>
                          <div className="key-input-wrapper">
                            <input
                              type={showKeys[preset.id] ? 'text' : 'password'}
                              value={provider.apiKey}
                              onChange={(e) =>
                                setProviders((prev) => ({
                                  ...prev,
                                  [preset.id]: { ...prev[preset.id], apiKey: e.target.value },
                                }))
                              }
                              placeholder={preset.env ? `${preset.env} ortam değişkeni de kullanabilirsiniz` : 'API anahtarı girin'}
                            />
                            <button
                              type="button"
                              className="icon-button small"
                              onClick={() => toggleKeyVisibility(preset.id)}
                              aria-label="Görünürlüğü değiştir"
                            >
                              {showKeys[preset.id] ? (
                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                                  <path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"></path>
                                  <line x1="1" y1="1" x2="23" y2="23"></line>
                                </svg>
                              ) : (
                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                                  <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"></path>
                                  <circle cx="12" cy="12" r="3"></circle>
                                </svg>
                              )}
                            </button>
                          </div>
                          {preset.console && (
                            <span className="setting-hint">Anahtar: <a href={preset.console} target="_blank" rel="noopener">{preset.console}</a></span>
                          )}
                        </div>
                      )}
                      <div className="setting-row">
                        <label>Sunucu Adresi (Base URL)</label>
                        <input
                          type="text"
                          value={provider.baseURL}
                          onChange={(e) =>
                            setProviders((prev) => ({
                              ...prev,
                              [preset.id]: { ...prev[preset.id], baseURL: e.target.value },
                            }))
                          }
                          placeholder={preset.baseURL || 'https://api.example.com/v1'}
                        />
                        {preset.local && (
                          <span className="setting-hint">Örnek: http://127.0.0.1:11434/v1 · <code>ollama serve</code></span>
                        )}
                      </div>
                    </div>
                    <div className="provider-actions">
                      {getProviderStatus(preset.id).connected ? (
                        <button
                          className="btn btn-danger"
                          onClick={() => handleSaveProvider(preset.id, { enabled: false, apiKey: '' })}
                          disabled={saving}
                        >
                          Bağlantıyı Kes
                        </button>
                      ) : (
                        <button
                          className="btn btn-primary"
                          onClick={() =>
                            handleSaveProvider(preset.id, {
                              apiKey: provider.apiKey || undefined,
                              baseURL: provider.baseURL || undefined,
                              enabled: true,
                            })
                          }
                          disabled={saving || (!preset.local && !provider.apiKey && !provider.baseURL)}
                        >
                          {preset.local ? 'Yerel Sunucuyu Etkinleştir' : 'Bağla'}
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
          {tab === 'appearance' && (
            <div className="settings-content">
              <div className="setting-row">
                <label>Tema</label>
                <div className="theme-picker">
                  {(['dark', 'light'] as const).map((t) => (
                    <button
                      key={t}
                      className={`btn ${theme === t ? 'btn-primary' : 'btn-secondary'}`}
                      onClick={() => void handleSaveTheme(t)}
                    >
                      {t.charAt(0).toUpperCase() + t.slice(1)}
                    </button>
                  ))}
                </div>
              </div>
            </div>
          )}
          {tab === 'advanced' && (
            <div className="settings-content">
              <div className="setting-row">
                <label>Yapılandırma dizini</label>
                <code>{config?.sources?.join(', ') || 'varsayılan konum'}</code>
              </div>
              <div className="setting-row">
                <p className="muted">API anahtarları genel yapılandırma dosyasında 0600 izinleriyle saklanır.</p>
              </div>
            </div>
          )}
        </div>
        <div className="modal-footer">
          <button className="btn btn-secondary" onClick={onClose}>Kapat</button>
        </div>
      </div>
    </div>
  );
}