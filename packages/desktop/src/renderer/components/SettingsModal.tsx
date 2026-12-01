import { useState, useEffect } from 'react';
import { api } from '../api';

interface SettingsModalProps {
  config: any;
  onClose: () => void;
  onSaved: () => void;
}

type Tab = 'keys' | 'appearance' | 'advanced';

export function SettingsModal({ config, onClose, onSaved }: SettingsModalProps) {
  const [tab, setTab] = useState<Tab>('keys');
  const [providers, setProviders] = useState<Record<string, { apiKey: string; baseURL: string }>>({});
  const [showKeys, setShowKeys] = useState<Record<string, boolean>>({});
  const [theme, setTheme] = useState<'dark' | 'light'>(config?.ui?.theme === 'light' ? 'light' : 'dark');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const loaded: Record<string, { apiKey: string; baseURL: string }> = {};
    for (const [id, provider] of Object.entries(config?.providers || {})) {
      loaded[id] = {
        apiKey: (provider as any).apiKey === 'local' ? '' : ((provider as any).apiKey || ''),
        baseURL: (provider as any).baseURL || '',
      };
    }
    setProviders(loaded);
    setTheme(config?.ui?.theme === 'light' ? 'light' : 'dark');
  }, [config]);

  const handleSaveKeys = async () => {
    setSaving(true);
    setError(null);
    try {
      for (const [id, provider] of Object.entries(providers)) {
        const apiKey = provider.apiKey.trim();
        const baseURL = provider.baseURL.trim();
        if (!apiKey && !baseURL) continue;
        // Stored in the global config file with 0600 permissions,
        // the same security model as the CLI's /keys flow.
        const payload: { apiKey?: string; baseURL?: string } = {};
        if (apiKey) payload.apiKey = apiKey;
        if (baseURL) payload.baseURL = baseURL;
        await api.saveProvider(id, payload);
      }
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

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal settings-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Settings</h3>
          <button className="close-button" onClick={onClose} aria-label="Close">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <line x1="18" y1="6" x2="6" y2="18"></line>
              <line x1="6" y1="6" x2="18" y2="18"></line>
            </svg>
          </button>
        </div>
        <div className="modal-body">
          <div className="settings-tabs" role="tablist">
            {(['keys', 'appearance', 'advanced'] as Tab[]).map((t) => (
              <button
                key={t}
                role="tab"
                aria-selected={tab === t}
                className={`tab ${tab === t ? 'active' : ''}`}
                onClick={() => setTab(t)}
              >
                {t === 'keys' ? 'API Keys' : t === 'appearance' ? 'Appearance' : 'Advanced'}
              </button>
            ))}
          </div>
          {error && <div className="error-message">{error}</div>}
          {tab === 'keys' && (
            <div className="settings-content">
              {Object.entries(providers).map(([id, provider]) => (
                <div key={id} className="provider-settings">
                  <h4>{id.charAt(0).toUpperCase() + id.slice(1)}</h4>
                  <div className="setting-row">
                    <label>API Key</label>
                    <div className="key-input-wrapper">
                      <input
                        type={showKeys[id] ? 'text' : 'password'}
                        value={provider.apiKey}
                        onChange={(e) =>
                          setProviders((prev) => ({ ...prev, [id]: { ...prev[id], apiKey: e.target.value } }))
                        }
                        placeholder="Enter API key"
                      />
                      <button type="button" className="icon-button small" onClick={() => toggleKeyVisibility(id)} aria-label="Toggle visibility">
                        {showKeys[id] ? (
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
                  </div>
                  <div className="setting-row">
                    <label>Base URL</label>
                    <input
                      type="text"
                      value={provider.baseURL}
                      onChange={(e) =>
                        setProviders((prev) => ({ ...prev, [id]: { ...prev[id], baseURL: e.target.value } }))
                      }
                      placeholder="https://api.example.com/v1"
                    />
                  </div>
                </div>
              ))}
            </div>
          )}
          {tab === 'appearance' && (
            <div className="settings-content">
              <div className="setting-row">
                <label>Theme</label>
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
                <label>Config directory</label>
                <code>{config?.sources?.join(', ') || 'default location'}</code>
              </div>
              <div className="setting-row">
                <p className="muted">API keys are stored in the global config file with 0600 permissions.</p>
              </div>
            </div>
          )}
        </div>
        <div className="modal-footer">
          <button className="btn btn-secondary" onClick={onClose}>Cancel</button>
          {tab === 'keys' && (
            <button className="btn btn-primary" onClick={() => void handleSaveKeys()} disabled={saving}>
              {saving ? 'Saving...' : 'Save'}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
