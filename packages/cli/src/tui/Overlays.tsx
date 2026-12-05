import React, { useEffect, useMemo, useState } from 'react';
import { Box, Text, useInput, useStdout } from 'ink';
import type { CodedConfig, ModeDefinition, ModelInfo, ProviderPreset, SessionMeta } from '@coded/core';
import { PROVIDER_PRESETS, connectedProviderIds, providerPreset } from '@coded/core';
import { theme } from './theme.js';
import { formatTokens, modeDescription, relativeTime, shortenPath } from './format.js';
import {
  disconnectProvider,
  maskKey,
  saveDefaultModel,
  saveProvider,
} from '../setup.js';

export function OverlayFrame({
  title,
  subtitle,
  footer,
  children,
}: {
  title: string;
  subtitle?: string;
  footer: string;
  children: React.ReactNode;
}): React.JSX.Element {
  return (
    <Box
      flexDirection="column"
      borderStyle="round"
      borderColor={theme.accent}
      paddingX={1}
      marginTop={1}
    >
      <Box>
        <Text bold color={theme.accentSoft}>
          {title}
        </Text>
        {subtitle ? <Text color={theme.faint}> {subtitle}</Text> : null}
      </Box>
      <Box flexDirection="column" marginTop={1}>
        {children}
      </Box>
      <Box marginTop={1}>
        <Text color={theme.faint}>{footer}</Text>
      </Box>
    </Box>
  );
}

function useListKeys(length: number, onSelect: (index: number) => void, onClose: () => void) {
  const [index, setIndex] = useState(0);

  useInput((input, key) => {
    if (key.escape) {
      onClose();
      return;
    }
    if (key.upArrow) {
      setIndex((current) => (length === 0 ? 0 : (current - 1 + length) % length));
      return;
    }
    if (key.downArrow) {
      setIndex((current) => (length === 0 ? 0 : (current + 1) % length));
      return;
    }
    if (key.return && length > 0) {
      onSelect(index);
    }
  });

  return [index, setIndex] as const;
}

export function ModelPicker({
  models,
  current,
  config,
  onSelect,
  onNeedKey,
  onClose,
  loading = false,
}: {
  models: ModelInfo[];
  current: string;
  config: CodedConfig;
  onSelect: (ref: string) => void;
  onNeedKey: (providerId: string) => void;
  onClose: () => void;
  loading?: boolean;
}): React.JSX.Element {
  const configured = useMemo(
    () => new Set(connectedProviderIds(config.providers)),
    [config.providers],
  );
  const [search, setSearch] = useState('');
  const [searchMode, setSearchMode] = useState(false);

  const filteredModels = useMemo(() => {
    if (!search.trim()) return models;
    const q = search.toLowerCase();
    return models.filter(
      (m) =>
        m.id.toLowerCase().includes(q) ||
        m.label.toLowerCase().includes(q) ||
        m.provider.toLowerCase().includes(q) ||
        `${m.provider}/${m.id}`.toLowerCase().includes(q),
    );
  }, [models, search]);

  const currentIndex = Math.max(
    0,
    filteredModels.findIndex((model) => `${model.provider}/${model.id}` === current),
  );
  const [index, setIndex] = useListKeys(
    filteredModels.length,
    (selected) => {
      const model = filteredModels[selected];
      if (!model) return;
      if (!configured.has(model.provider)) {
        onNeedKey(model.provider);
        return;
      }
      onSelect(`${model.provider}/${model.id}`);
    },
    onClose,
  );

  useEffect(() => {
    setIndex(currentIndex);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [currentIndex]);

  useInput((input, key) => {
    if (searchMode) {
      if (key.escape) {
        setSearchMode(false);
        setSearch('');
        return;
      }
      if (key.return) {
        setSearchMode(false);
        return;
      }
      if (key.backspace || key.delete) {
        setSearch((s) => s.slice(0, -1));
        return;
      }
      if (input && !key.ctrl && !key.meta && !key.tab) {
        const printable = input.replace(/\r/g, '');
        if ([...printable].every((char) => char >= ' ')) {
          setSearch((s) => s + printable);
        }
      }
      return;
    }
    if (input === '/') {
      setSearchMode(true);
      return;
    }
  });

  const visible = 10;
  const start = Math.max(0, Math.min(index - Math.floor(visible / 2), filteredModels.length - visible));
  const slice = filteredModels.slice(start, start + visible);

  if (loading) {
    return (
      <OverlayFrame title="Modeller" subtitle={current} footer="esc kapat">
        <Text color={theme.muted}>OpenRouter model listesi yükleniyor…</Text>
      </OverlayFrame>
    );
  }

  if (models.length === 0) {
    return (
      <OverlayFrame title="Modeller" subtitle={current} footer="esc kapat · /providers sağlayıcı bağla">
        <Text color={theme.warning}>Bağlı sağlayıcı yok.</Text>
        <Box marginTop={1} flexDirection="column">
          <Text color={theme.muted}>
            Model listesi yalnızca bağlı sağlayıcıların modellerini gösterir.
          </Text>
          <Text color={theme.faint}>
            /providers yazıp bir sağlayıcı bağla, sonra /model ile model seç.
          </Text>
        </Box>
      </OverlayFrame>
    );
  }

  return (
    <OverlayFrame
      title="Modeller"
      subtitle={current}
      footer={searchMode
        ? 'yazıyorsunuz… · enter/esc araç çubuğuna dön'
        : '↑↓ seç · enter onayla · / ara · esc kapat · özel kimlik için /model sağlayıcı/model'}
    >
      {searchMode && (
        <Box marginBottom={1} flexDirection="row">
          <Text color={theme.accent}>/ </Text>
          <Text color={theme.text}>{search}</Text>
          <Text inverse color={theme.accent}> </Text>
          <Text color={theme.faint}>  ({filteredModels.length} / {models.length})</Text>
        </Box>
      )}
      {start > 0 ? <Text color={theme.faint}>↑ daha fazla</Text> : null}
      {slice.map((model, offset) => {
        const absolute = start + offset;
        const selected = absolute === index;
        const ref = `${model.provider}/${model.id}`;
        const ready = configured.has(model.provider);
        return (
          <Box key={ref} flexDirection="column">
            <Box>
              <Text color={selected ? theme.accent : theme.faint}>{selected ? '❯ ' : '  '}</Text>
              <Text color={selected ? theme.accentSoft : ready ? theme.text : theme.muted} bold={selected}>
                {model.label}
              </Text>
              {model.recommended ? <Text color={theme.warning}> ★</Text> : null}
              {!ready ? <Text color={theme.error}> anahtar yok</Text> : null}
            </Box>
            <Box paddingLeft={2}>
              <Text color={theme.faint}>
                {ref} · {formatTokens(model.contextWindow)} ctx
                {model.local ? ' · local' : ''}
              </Text>
            </Box>
          </Box>
        );
      })}
      {start + visible < models.length ? <Text color={theme.faint}>↓ daha fazla</Text> : null}
    </OverlayFrame>
  );
}

export function ModePicker({
  modes,
  current,
  onSelect,
  onClose,
}: {
  modes: ModeDefinition[];
  current: string;
  onSelect: (id: string) => void;
  onClose: () => void;
}): React.JSX.Element {
  const initial = Math.max(0, modes.findIndex((mode) => mode.id === current));
  const [index, setIndex] = useListKeys(modes.length, (selected) => {
    const mode = modes[selected];
    if (mode) onSelect(mode.id);
  }, onClose);

  useEffect(() => {
    setIndex(initial);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <OverlayFrame title="Modlar" subtitle={current} footer="↑↓ seç · enter geç · esc kapat">
      {modes.map((mode, offset) => {
        const selected = offset === index;
        const active = mode.id === current;
        return (
          <Box key={mode.id} flexDirection="column">
            <Box>
              <Text color={selected ? theme.accent : theme.faint}>{selected ? '❯ ' : '  '}</Text>
              <Text color={selected ? theme.accentSoft : theme.text} bold={selected || active}>
                {mode.name}
              </Text>
              {active ? <Text color={theme.success}> ● etkin</Text> : null}
              <Text color={theme.faint}> · yazma: {mode.permissions.write}</Text>
            </Box>
            <Box paddingLeft={2}>
              <Text color={theme.faint}>{modeDescription(mode)}</Text>
            </Box>
          </Box>
        );
      })}
    </OverlayFrame>
  );
}

export function HelpOverlay({ onClose }: { onClose: () => void }): React.JSX.Element {
  useInput((input, key) => {
    if (key.escape || key.return || input === 'q') onClose();
  });

  return (
    <OverlayFrame title="Yardım" footer="esc kapat · PgUp/PgDn sohbet">
      <Box flexDirection="row">
        <Box flexDirection="column" marginRight={2}>
          <Text color={theme.accentSoft} bold>
            Komutlar
          </Text>
          <HelpRow command="/help" text="Yardım" />
          <HelpRow command="/mode" text="Build / Plan" />
          <HelpRow command="/model" text="Model değiştir" />
          <HelpRow command="/providers" text="Sağlayıcıları yönet" />
          <HelpRow command="/theme" text="Renk teması" />
          <HelpRow command="/verbose" text="Araç detayı" />
          <HelpRow command="/keys" text="API anahtarı (alias)" />
          <HelpRow command="/clear" text="Sohbeti temizle" />
          <HelpRow command="/compact" text="Bağlamı düşür" />
          <HelpRow command="/fork" text="Oturumu ayır" />
          <HelpRow command="/init" text="AGENTS.md üret" />
          <HelpRow command="/sessions" text="Oturumlar" />
          <HelpRow command="/usage" text="Token kullanımı" />
          <HelpRow command="/exit" text="Çık" />
        </Box>
        <Box flexDirection="column">
          <Text color={theme.accentSoft} bold>
            Tuşlar
          </Text>
          <HelpRow command="Enter" text="Mesajı gönder" />
          <HelpRow command="Ctrl+J" text="Yeni satır" />
          <HelpRow command="Shift+Tab" text="Mod değiştir" />
          <HelpRow command="Ctrl+P" text="Duraklat" />
          <HelpRow command="Ctrl+C" text="Durdur / çık" />
          <HelpRow command="↑ / ↓" text="Girdi geçmişi" />
          <HelpRow command="PgUp/PgDn" text="Sohbette kaydır" />
          <HelpRow command="Ctrl+↑/↓" text="Sohbette kaydır (alternatif)" />
          <HelpRow command="Alt+D" text="Araç detayı" />
          <HelpRow command="Ctrl+L" text="Ekranı temizle" />
          <HelpRow command="@" text="Dosya mention" />
          <HelpRow command="y / a / n" text="İzin / oturum / ret" />
          <HelpRow command="d / e" text="Diff / editör" />
        </Box>
      </Box>
    </OverlayFrame>
  );
}

function HelpRow({ command, text }: { command: string; text: string }): React.JSX.Element {
  return (
    <Box>
      <Box width={13}>
        <Text color={theme.cyan} wrap="truncate-end">
          {command}
        </Text>
      </Box>
      <Text color={theme.muted} wrap="truncate-end">
        {text}
      </Text>
    </Box>
  );
}

/**
 * `/providers` — the full catalog. Connected providers sort to the top, Enter
 * connects or replaces a key, `d` disconnects. Connecting a provider never
 * switches the active model; the model picker simply starts listing it.
 */
export function ProvidersOverlay({
  config,
  onSaved,
  onClose,
}: {
  config: CodedConfig;
  onSaved: (providerId: string, connected: boolean) => void;
  onClose: () => void;
}): React.JSX.Element {
  const { stdout } = useStdout();
  const rows = (stdout as unknown as { rows?: number }).rows ?? 40;
  const visible = Math.max(5, Math.min(11, rows - 22));

  const connected = useMemo(
    () => new Set(connectedProviderIds(config.providers)),
    [config.providers],
  );
  const ordered = useMemo(
    () =>
      [...PROVIDER_PRESETS].sort(
        (a, b) => Number(connected.has(b.id)) - Number(connected.has(a.id)),
      ),
    [connected],
  );

  const [selectedId, setSelectedId] = useState(() => ordered[0]?.id ?? PROVIDER_PRESETS[0]!.id);
  const [step, setStep] = useState<'list' | 'key' | 'url'>('list');
  const [targetId, setTargetId] = useState<string | undefined>(undefined);
  const [text, setText] = useState('');

  const index = Math.max(0, ordered.findIndex((preset) => preset.id === selectedId));
  const selected = ordered[index];
  const target = targetId ? providerPreset(targetId) : undefined;
  const targetConfig = targetId ? config.providers[targetId] : undefined;

  const move = (delta: number): void => {
    if (ordered.length === 0) return;
    const next = (index + delta + ordered.length) % ordered.length;
    setSelectedId(ordered[next]!.id);
  };

  useInput((input, key) => {
    if (step !== 'list') {
      if (key.escape) {
        setStep('list');
        setText('');
        return;
      }
      if (key.return && target) {
        if (step === 'key') {
          const value = text.trim();
          if (!value && !targetConfig?.apiKey) return;
          saveProvider(target.id, {
            ...(value ? { apiKey: value } : {}),
            type: target.type,
            enabled: true,
          });
          onSaved(target.id, true);
          setStep('list');
          setText('');
          return;
        }
        const baseURL = text.trim() || target.baseURL || 'http://127.0.0.1:11434/v1';
        saveProvider(target.id, { baseURL, type: 'openai', enabled: true });
        onSaved(target.id, true);
        setStep('list');
        setText('');
        return;
      }
      if (key.backspace || key.delete) {
        setText((current) => current.slice(0, -1));
        return;
      }
      if (input && !key.ctrl && !key.meta && !key.tab) {
        const printable = input.replace(/\r/g, '');
        if ([...printable].every((char) => char >= ' ')) {
          setText((current) => current + printable);
        }
      }
      return;
    }

    if (key.escape) {
      onClose();
      return;
    }
    if (key.upArrow) {
      move(-1);
      return;
    }
    if (key.downArrow) {
      move(1);
      return;
    }
    if (input === 'd' && selected && connected.has(selected.id)) {
      disconnectProvider(selected.id);
      onSaved(selected.id, false);
      return;
    }
    if (key.return && selected) {
      setTargetId(selected.id);
      setText(
        selected.local
          ? config.providers[selected.id]?.baseURL ?? selected.baseURL ?? ''
          : '',
      );
      setStep(selected.local ? 'url' : 'key');
    }
  });

  if (step !== 'list' && target) {
    const title =
      step === 'key' ? `${target.name} · API anahtarı` : `${target.name} · sunucu adresi`;
    return (
      <OverlayFrame title={title} footer="enter kaydet · esc geri">
        {step === 'key' ? (
          <Box flexDirection="column">
            <Text color={theme.muted}>
              {target.name} anahtarını yapıştır. Yalnızca ~/.coded/config.json içinde 0600 izniyle
              saklanır; {target.name} dışında hiçbir yere gönderilmez.
            </Text>
            <Box marginTop={1}>
              <Text color={theme.accent}>❯ </Text>
              <Text color={theme.text}>
                {text ? '•'.repeat(Math.min(text.length, 56)) + (text.length > 56 ? '…' : '') : ''}
              </Text>
              <Text inverse> </Text>
            </Box>
            <Box marginTop={1} flexDirection="column">
              <Text color={theme.faint}>
                {targetConfig?.apiKey
                  ? 'Mevcut anahtar korunacak; değiştirmek için yenisini yaz.'
                  : `${target.env ?? 'OPENAI_API_KEY'} ortam değişkenini de kullanabilirsin.`}
              </Text>
              {target.console ? (
                <Text color={theme.faint} wrap="truncate-end">
                  Anahtar: {target.console}
                </Text>
              ) : null}
            </Box>
          </Box>
        ) : (
          <Box flexDirection="column">
            <Text color={theme.muted}>
              OpenAI uyumlu yerel sunucunun adresi. Ollama varsayılanı 127.0.0.1:11434.
            </Text>
            <Box marginTop={1}>
              <Text color={theme.accent}>❯ </Text>
              <Text color={theme.text}>{text}</Text>
              <Text inverse> </Text>
            </Box>
            <Box marginTop={1}>
              <Text color={theme.faint}>
                Örnek: http://127.0.0.1:11434/v1 · ollama serve
              </Text>
            </Box>
          </Box>
        )}
      </OverlayFrame>
    );
  }

  const start = Math.max(
    0,
    Math.min(index - Math.floor(visible / 2), ordered.length - visible),
  );
  const slice = ordered.slice(start, start + visible).filter(
    (preset): preset is ProviderPreset => Boolean(preset),
  );

  return (
    <OverlayFrame
      title="Sağlayıcılar"
      subtitle={`${connected.size} bağlı · ${ordered.length} sağlayıcı`}
      footer="↑↓ gez · enter bağla / anahtarı değiştir · d bağlantıyı kes · esc kapat"
    >
      {start > 0 ? <Text color={theme.faint}>↑ daha fazla</Text> : null}
      {slice.map((preset, offset) => {
        const absolute = start + offset;
        const isSelected = absolute === index;
        const ready = connected.has(preset.id);
        return (
          <Box key={preset.id}>
            <Text color={isSelected ? theme.accent : theme.faint}>
              {isSelected ? '❯ ' : '  '}
            </Text>
            <Text color={ready ? theme.success : theme.faint}>{ready ? '● ' : '○ '}</Text>
            <Box width={16}>
              <Text
                bold={isSelected}
                color={isSelected ? theme.accentSoft : theme.text}
                wrap="truncate-end"
              >
                {preset.name}
              </Text>
            </Box>
            <Box flexGrow={1}>
              <Text color={theme.faint} wrap="truncate-end">
                {preset.description} · {preset.env ?? 'yerel'}
              </Text>
            </Box>
            <Text color={ready ? theme.success : theme.faint}>
              {ready ? (preset.local ? 'bağlı · yerel' : maskKey(config.providers[preset.id]?.apiKey)) : 'bağla'}
            </Text>
          </Box>
        );
      })}
      {start + visible < ordered.length ? <Text color={theme.faint}>↓ daha fazla</Text> : null}
      <Box marginTop={1}>
        <Text color={theme.faint} wrap="truncate-end">
          Bağlanan sağlayıcının modelleri /model listesinde görünür; geçerli model değişmez.
        </Text>
      </Box>
    </OverlayFrame>
  );
}

export function SessionPicker({
  sessions,
  onSelect,
  onClose,
}: {
  sessions: SessionMeta[];
  onSelect: (id: string) => void;
  onClose: () => void;
}): React.JSX.Element {
  const [index, setIndex] = useListKeys(sessions.length, (selected) => {
    const session = sessions[selected];
    if (session) onSelect(session.id);
  }, onClose);

  const visible = 10;
  const start = Math.max(0, Math.min(index - Math.floor(visible / 2), sessions.length - visible));
  const slice = sessions.slice(start, start + visible);

  return (
    <OverlayFrame
      title="Oturumlar"
      subtitle={`${sessions.length} kayıtlı`}
      footer="↑↓ seç · enter devam et · esc kapat"
    >
      {sessions.length === 0 ? (
        <Text color={theme.muted}>Bu çalışma alanında henüz kayıtlı oturum yok.</Text>
      ) : null}
      {start > 0 ? <Text color={theme.faint}>↑ daha fazla</Text> : null}
      {slice.map((session, offset) => {
        const absolute = start + offset;
        const selected = absolute === index;
        return (
          <Box key={session.id} flexDirection="column">
            <Box>
              <Text color={selected ? theme.accent : theme.faint}>{selected ? '❯ ' : '  '}</Text>
              <Text color={selected ? theme.accentSoft : theme.text} bold={selected}>
                {session.title}
              </Text>
            </Box>
            <Box paddingLeft={2}>
              <Text color={theme.faint}>
                {relativeTime(session.updatedAt)} · {session.mode} · {session.model}
              </Text>
            </Box>
          </Box>
        );
      })}
      {start + visible < sessions.length ? <Text color={theme.faint}>↓ daha fazla</Text> : null}
    </OverlayFrame>
  );
}

interface ProviderOption {
  id: string;
  name: string;
  description: string;
  env: string;
  defaultModel: string;
  type: 'openai' | 'anthropic' | 'google';
  local: boolean;
  baseURL?: string;
}

const PROVIDERS: ProviderOption[] = PROVIDER_PRESETS.map((preset) => {
  const fallbackModel = preset.models[0]?.id;
  const defaultModel = preset.defaultModel ?? fallbackModel;
  return {
    id: preset.id,
    name: preset.name,
    description: preset.description,
    env: preset.env ?? 'yerel',
    defaultModel: defaultModel ? `${preset.id}/${defaultModel}` : preset.id,
    type: preset.type,
    local: Boolean(preset.local),
    baseURL: preset.baseURL,
  };
});

export interface SetupResult {
  providerId: string;
  modelRef: string;
}

export function SetupOverlay({
  config,
  initialProvider,
  onComplete,
  onCancel,
}: {
  config: CodedConfig;
  initialProvider?: string;
  onComplete: (result: SetupResult) => void;
  onCancel: () => void;
}): React.JSX.Element {
  const initialIndex = Math.max(
    0,
    PROVIDERS.findIndex((provider) => provider.id === initialProvider),
  );
  const initial = PROVIDERS[initialIndex]!;
  const { stdout } = useStdout();
  const rows = (stdout as unknown as { rows?: number }).rows ?? 40;
  const visible = Math.max(5, Math.min(10, rows - 24));
  const [providerIndex, setProviderIndex] = useState(initialIndex);
  const [step, setStep] = useState<'provider' | 'key' | 'baseURL' | 'model'>(
    initialProvider ? (initial.local ? 'baseURL' : 'key') : 'provider',
  );
  const [text, setText] = useState('');
  const [baseUrl, setBaseUrl] = useState(
    config.providers.local?.baseURL ?? initial.baseURL ?? 'http://127.0.0.1:11434/v1',
  );
  const provider = PROVIDERS[providerIndex]!;
  const configured = useMemo(
    () => new Set(connectedProviderIds(config.providers)),
    [config.providers],
  );

  useEffect(() => {
    if (step === 'baseURL') {
      setText(
        config.providers[provider.id]?.baseURL ??
          provider.baseURL ??
          'http://127.0.0.1:11434/v1',
      );
    }
    if (step === 'model') {
      setText(provider.defaultModel.split('/').slice(1).join('/'));
    }
  }, [step, config, provider.id, provider.baseURL, provider.defaultModel]);

  useInput((input, key) => {
    if (step === 'provider') {
      if (key.escape) return onCancel();
      if (key.upArrow) {
        setProviderIndex((current) => (current - 1 + PROVIDERS.length) % PROVIDERS.length);
        return;
      }
      if (key.downArrow) {
        setProviderIndex((current) => (current + 1) % PROVIDERS.length);
        return;
      }
      if (key.return) {
        const chosen = PROVIDERS[providerIndex]!;
        if (chosen.local) {
          setText(
            config.providers[chosen.id]?.baseURL ??
              chosen.baseURL ??
              'http://127.0.0.1:11434/v1',
          );
          setStep('baseURL');
        } else {
          setText('');
          setStep('key');
        }
      }
      return;
    }

    if (key.escape) {
      setStep('provider');
      setText('');
      return;
    }

    if (key.return) {
      if (step === 'key') {
        const apiKey = text.trim();
        if (!apiKey) return;
        saveProvider(provider.id, { apiKey, type: provider.type, enabled: true });
        saveDefaultModel(provider.defaultModel);
        onComplete({ providerId: provider.id, modelRef: provider.defaultModel });
        return;
      }
      if (step === 'baseURL') {
        const value = text.trim() || provider.baseURL || 'http://127.0.0.1:11434/v1';
        setBaseUrl(value);
        setStep('model');
        return;
      }
      if (step === 'model') {
        const raw = text.trim() || provider.defaultModel.split('/').slice(1).join('/');
        const modelRef = raw.includes('/') ? raw : `${provider.id}/${raw}`;
        saveProvider(provider.id, { baseURL: baseUrl, type: 'openai', enabled: true });
        saveDefaultModel(modelRef);
        onComplete({ providerId: provider.id, modelRef });
      }
      return;
    }

    if (key.backspace || key.delete) {
      setText((current) => current.slice(0, -1));
      return;
    }

    if (input && !key.ctrl && !key.meta && !key.tab) {
      const printable = input.replace(/\r/g, '');
      if ([...printable].every((char) => char >= ' ')) {
        setText((current) => current + printable);
      }
    }
  });

  if (step === 'provider') {
    const start = Math.max(
      0,
      Math.min(providerIndex - Math.floor(visible / 2), PROVIDERS.length - visible),
    );
    const slice = PROVIDERS.slice(start, start + visible);
    return (
      <OverlayFrame
        title="Model bağla"
        subtitle={`${configured.size} bağlı · ${PROVIDERS.length} sağlayıcı`}
        footer="↑↓ seç · enter devam · esc çık"
      >
        <Text color={theme.muted}>
          Bir sağlayıcı seç. Anahtarlar ~/.coded/config.json dosyasına 0600 izniyle yerel olarak
          kaydedilir.
        </Text>
        <Box flexDirection="column" marginTop={1}>
          {start > 0 ? <Text color={theme.faint}>↑ daha fazla</Text> : null}
          {slice.map((option, offset) => {
            const absolute = start + offset;
            const selected = absolute === providerIndex;
            const ready = configured.has(option.id);
            return (
              <Box key={option.id} flexDirection="column">
                <Box>
                  <Text color={selected ? theme.accent : theme.faint}>{selected ? '❯ ' : '  '}</Text>
                  <Text color={selected ? theme.accentSoft : theme.text} bold={selected}>
                    {option.name}
                  </Text>
                  {ready ? <Text color={theme.success}> ✓ hazır</Text> : null}
                </Box>
                <Box paddingLeft={2}>
                  <Text color={theme.faint} wrap="truncate-end">
                    {option.description} · {option.env}
                  </Text>
                </Box>
              </Box>
            );
          })}
          {start + visible < PROVIDERS.length ? (
            <Text color={theme.faint}>↓ daha fazla</Text>
          ) : null}
        </Box>
      </OverlayFrame>
    );
  }

  const title =
    step === 'key'
      ? `${provider.name} API anahtarı`
      : step === 'baseURL'
        ? 'Yerel model sunucusu'
        : 'Yerel model';

  return (
    <OverlayFrame title={title} footer="enter kaydet · esc geri">
      {step === 'key' ? (
        <Box flexDirection="column">
          <Text color={theme.muted}>
            {provider.name} API anahtarını yapıştır. Yalnızca yerelde saklanır, {provider.name}{' '}
            dışında hiçbir yere gönderilmez.
          </Text>
          <Box marginTop={1}>
            <Text color={theme.accent}>❯ </Text>
            <Text color={theme.text}>
              {text ? '•'.repeat(Math.min(text.length, 48)) + (text.length > 48 ? '…' : '') : ''}
            </Text>
            <Text inverse> </Text>
          </Box>
          <Box marginTop={1}>
            <Text color={theme.faint}>
              İpucu: anahtarı yapılandırma dosyasında tutmamak için {provider.env} kullan.
            </Text>
          </Box>
        </Box>
      ) : step === 'baseURL' ? (
        <Box flexDirection="column">
          <Text color={theme.muted}>
            Yerel sunucunun OpenAI uyumlu adresi. Ollama varsayılanı
            127.0.0.1:11434.
          </Text>
          <Box marginTop={1}>
            <Text color={theme.accent}>❯ </Text>
            <Text color={theme.text}>{text}</Text>
            <Text inverse> </Text>
          </Box>
          <Box marginTop={1}>
            <Text color={theme.faint}>
              Ollama: ollama serve && ollama pull qwen2.5-coder:7b
            </Text>
          </Box>
        </Box>
      ) : (
        <Box flexDirection="column">
          <Text color={theme.muted}>Sunucunun sunduğu model kimliği.</Text>
          <Box marginTop={1}>
            <Text color={theme.accent}>❯ </Text>
            <Text color={theme.text}>{text}</Text>
            <Text inverse> </Text>
          </Box>
          <Box marginTop={1}>
            <Text color={theme.faint}>Örnek: qwen2.5-coder:7b · llama3.3:70b</Text>
          </Box>
        </Box>
      )}
    </OverlayFrame>
  );
}

export function projectLabel(workspace: string): string {
  return shortenPath(workspace, 40);
}
