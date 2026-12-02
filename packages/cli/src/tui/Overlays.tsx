import React, { useEffect, useMemo, useState } from 'react';
import { Box, Text, useInput } from 'ink';
import type { CodedConfig, ModeDefinition, ModelInfo, SessionMeta } from '@coded/core';
import { configuredProviders } from '@coded/core';
import { theme } from './theme.js';
import { formatTokens, modeDescription, relativeTime, shortenPath } from './format.js';
import { saveDefaultModel, saveProvider } from '../setup.js';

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
}: {
  models: ModelInfo[];
  current: string;
  config: CodedConfig;
  onSelect: (ref: string) => void;
  onNeedKey: (providerId: string) => void;
  onClose: () => void;
}): React.JSX.Element {
  const configured = useMemo(() => new Set(configuredProviders(config)), [config]);
  const currentIndex = Math.max(
    0,
    models.findIndex((model) => `${model.provider}/${model.id}` === current),
  );
  const [index, setIndex] = useListKeys(
    models.length,
    (selected) => {
      const model = models[selected];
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
  }, []);

  const visible = 10;
  const start = Math.max(0, Math.min(index - Math.floor(visible / 2), models.length - visible));
  const slice = models.slice(start, start + visible);

  return (
    <OverlayFrame
      title="Modeller"
      subtitle={current}
      footer="↑↓ seç · enter onayla · esc kapat · özel kimlik için /model sağlayıcı/model"
    >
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
          <HelpRow command="/theme" text="Renk teması" />
          <HelpRow command="/verbose" text="Araç detayı" />
          <HelpRow command="/keys" text="API anahtarı" />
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
}

const PROVIDERS: ProviderOption[] = [
  {
    id: 'anthropic',
    name: 'Anthropic',
    description: 'Claude Opus, Sonnet ve Haiku',
    env: 'ANTHROPIC_API_KEY',
    defaultModel: 'anthropic/claude-sonnet-4-5',
    type: 'anthropic',
  },
  {
    id: 'openai',
    name: 'OpenAI',
    description: 'GPT-5, GPT-4.1 ve o-serisi',
    env: 'OPENAI_API_KEY',
    defaultModel: 'openai/gpt-4.1',
    type: 'openai',
  },
  {
    id: 'google',
    name: 'Google',
    description: 'Gemini 2.5 Pro ve Flash',
    env: 'GEMINI_API_KEY',
    defaultModel: 'google/gemini-2.5-pro',
    type: 'google',
  },
  {
    id: 'meta',
    name: 'Meta',
    description: 'Muse Spark, Ember ve Wonder',
    env: 'META_API_KEY',
    defaultModel: 'meta/muse-spark-1.2-contributor',
    type: 'openai',
  },
  {
    id: 'openrouter',
    name: 'OpenRouter',
    description: 'Tek anahtarla Claude, GPT, Gemini, DeepSeek ve daha fazlası',
    env: 'OPENROUTER_API_KEY',
    defaultModel: 'openrouter/anthropic/claude-sonnet-4.5',
    type: 'openai',
  },
  {
    id: 'local',
    name: 'Yerel / Ollama',
    description: 'Makinenizdeki OpenAI uyumlu herhangi bir sunucu',
    env: 'OLLAMA_HOST',
    defaultModel: 'local/qwen2.5-coder:7b',
    type: 'openai',
  },
];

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
  const [providerIndex, setProviderIndex] = useState(initialIndex);
  const [step, setStep] = useState<'provider' | 'key' | 'baseURL' | 'model'>(
    initialProvider ? (initial.id === 'local' ? 'baseURL' : 'key') : 'provider',
  );
  const [text, setText] = useState('');
  const [baseUrl, setBaseUrl] = useState(
    config.providers.local?.baseURL ?? 'http://127.0.0.1:11434/v1',
  );
  const provider = PROVIDERS[providerIndex]!;
  const configured = useMemo(() => new Set(configuredProviders(config)), [config]);

  useEffect(() => {
    if (step === 'baseURL') {
      setText(config.providers.local?.baseURL ?? 'http://127.0.0.1:11434/v1');
    }
    if (step === 'model') {
      setText(provider.defaultModel.split('/').slice(1).join('/'));
    }
  }, [step, config, provider.defaultModel]);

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
        if (chosen.id === 'local') {
          setText(config.providers.local?.baseURL ?? 'http://127.0.0.1:11434/v1');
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
        saveProvider(provider.id, { apiKey, type: provider.type });
        saveDefaultModel(provider.defaultModel);
        onComplete({ providerId: provider.id, modelRef: provider.defaultModel });
        return;
      }
      if (step === 'baseURL') {
        const value = text.trim() || 'http://127.0.0.1:11434/v1';
        setBaseUrl(value);
        setStep('model');
        return;
      }
      if (step === 'model') {
        const raw = text.trim() || provider.defaultModel.split('/').slice(1).join('/');
        const modelRef = raw.includes('/') ? raw : `local/${raw}`;
        saveProvider('local', { baseURL: baseUrl, type: 'openai' });
        saveDefaultModel(modelRef);
        onComplete({ providerId: 'local', modelRef });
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
    return (
      <OverlayFrame
        title="Model bağla"
        subtitle="Coded modelden bağımsızdır"
        footer="↑↓ seç · enter devam · esc çık"
      >
        <Text color={theme.muted}>
          Bir sağlayıcı seç. Anahtarlar ~/.coded/config.json dosyasına 0600 izniyle yerel olarak
          kaydedilir.
        </Text>
        <Box flexDirection="column" marginTop={1}>
          {PROVIDERS.map((option, index) => {
            const selected = index === providerIndex;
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
                  <Text color={theme.faint}>
                    {option.description} · {option.env}
                  </Text>
                </Box>
              </Box>
            );
          })}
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
