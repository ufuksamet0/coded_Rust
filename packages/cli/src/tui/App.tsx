import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { execFileSync } from 'node:child_process';
import { Box, Text, useApp, useInput, useStdout } from 'ink';
import fg from 'fast-glob';
import {
  Agent,
  CodedError,
  ProviderRegistry,
  SessionStore,
  errorMessage,
  getMode,
  listModels,
  listModelsAsync,
  listModes,
  loadConfig,
  parseModelRef,
  type ChatMessage,
  type CodedConfig,
  type ModelInfo,
  type ConfirmFn,
  type ModeDefinition,
  type PermissionAnswer,
  type PermissionRequest,
  type SessionData,
  type SessionMeta,
  type ToolCall,
  type ToolResult,
} from '@coded/core';
import { TranscriptEntry } from './Transcript.js';
import { Markdown } from './Markdown.js';
import { PromptInput } from './PromptInput.js';
import { PermissionPrompt } from './PermissionPrompt.js';
import { StatusBar } from './StatusBar.js';
import { Header } from './Header.js';
import { Sidebar, useDashboardData } from './Sidebar.js';
import { windowItems } from './layout.js';
import {
  HelpOverlay,
  ModePicker,
  ModelPicker,
  ProvidersOverlay,
  SessionPicker,
  SetupOverlay,
  type SetupResult,
} from './Overlays.js';
import { theme, applyTheme, spinnerFrames } from './theme.js';
import { formatTokens, estimateCost, modeDescription, sparkline, summarizeCall, toolStats, uid } from './format.js';
import { markUsed } from './commands.js';
import { saveTheme } from '../setup.js';
import type {
  RunningTool,
  StreamingMessage,
  TranscriptItem,
} from './types.js';

type OverlayState =
  | { kind: 'help' }
  | { kind: 'models' }
  | { kind: 'modes' }
  | { kind: 'sessions' }
  | { kind: 'setup'; provider?: string }
  | { kind: 'providers' }
  | null;

type Status = 'idle' | 'thinking' | 'streaming' | 'tool' | 'permission';

export interface AppProps {
  workspace: string;
  config: CodedConfig;
  modelRef: string;
  modeId: string;
  version: string;
  yolo?: boolean;
  resume?: SessionData;
  initialPrompt?: string;
  needsSetup?: boolean;
  /** Provider to preselect on the setup screen (from -m or the saved model). */
  setupProvider?: string;
}

const FILE_IGNORES = [
  '**/node_modules/**',
  '**/.git/**',
  '**/dist/**',
  '**/build/**',
  '**/out/**',
  '**/.next/**',
  '**/coverage/**',
  '**/*.lock',
];

export function App(props: AppProps): React.JSX.Element {
  const { exit } = useApp();
  const { stdout } = useStdout();

  const [config, setConfig] = useState<CodedConfig>(props.config);
  const [modelRef, setModelRef] = useState(props.modelRef);
  const [mode, setMode] = useState<ModeDefinition>(() => getMode(props.config, props.modeId));
  const [items, setItems] = useState<TranscriptItem[]>(() => initialItems(props));
  const [streaming, setStreaming] = useState<StreamingMessage | null>(null);
  const [running, setRunning] = useState<RunningTool[]>([]);
  const [status, setStatus] = useState<Status>('idle');
  const [inputValue, setInputValue] = useState('');
  const [history, setHistory] = useState<string[]>([]);
  const [permission, setPermission] = useState<PermissionRequest | null>(null);
  const [overlay, setOverlay] = useState<OverlayState>(
    props.needsSetup ? { kind: 'setup', provider: props.setupProvider } : null,
  );
  const [sessions, setSessions] = useState<SessionMeta[]>([]);
  const [files, setFiles] = useState<string[]>([]);
  const [tokens, setTokens] = useState({
    inputTokens: props.resume?.usage?.inputTokens ?? 0,
    outputTokens: props.resume?.usage?.outputTokens ?? 0,
  });
  const [clearSignal, setClearSignal] = useState(0);
  const [busy, setBusy] = useState(false);
  const [tokPerSec, setTokPerSec] = useState(0);
  const [lastTool, setLastTool] = useState<{ summary: string; durationMs: number } | undefined>(undefined);
  const [verboseTools, setVerboseTools] = useState(false);
  const [scrollBack, setScrollBack] = useState(0);
  const [dims, setDims] = useState(() => readDims(stdout));

  useEffect(() => {
    applyTheme(config.ui.theme);
  }, [config.ui.theme]);

  useEffect(() => {
    const onResize = () => {
      setDims(readDims(stdout));
      // A resize invalidates any manual scroll offset.
      setScrollBack(0);
    };
    stdout.on('resize', onResize);
    return () => {
      stdout.off('resize', onResize);
    };
  }, [stdout]);

  const agentRef = useRef<Agent | null>(null);
  const abortRef = useRef<AbortController | null>(null);
  const resolverRef = useRef<((answer: PermissionAnswer) => void) | null>(null);
  const messagesRef = useRef<ChatMessage[]>(props.resume?.messages ?? []);
  const sessionIdRef = useRef<string | undefined>(props.resume?.meta.id);
  const busyRef = useRef(false);
  const turnStartedRef = useRef(Date.now());
  const initialSentRef = useRef(false);
  const pauseAfterToolRef = useRef(false);
  const verboseRef = useRef(false);
  const turnStartUsageRef = useRef({ inputTokens: 0, outputTokens: 0, at: Date.now() });
  const turnOutputCharsRef = useRef(0);
  const usageHistoryRef = useRef<Array<{ inputTokens: number; outputTokens: number }>>([]);
  const tick = useTick(busy);
  const spinner = spinnerFrames[Math.floor(tick / 80) % spinnerFrames.length]!;
  const elapsed = busy ? tick - turnStartedRef.current : 0;
  const narrow = dims.columns < 80;
  const showSidebar = dims.columns >= 104 && dims.rows >= 26;
  const { info, resources } = useDashboardData(props.workspace);

  const addItem = useCallback((item: TranscriptItem) => {
    setItems((current) => [...current, item]);
    // Auto-scroll to bottom if user was at the bottom
    setScrollBack((current) => (current === 0 ? 0 : current));
  }, []);

  const addNotice = useCallback(
    (text: string, tone: 'info' | 'success' | 'warning' = 'info') => {
      addItem({ id: uid('n'), type: 'notice', text, tone });
    },
    [addItem],
  );

  const addError = useCallback(
    (error: unknown) => {
      const message = errorMessage(error);
      let hint: string | undefined;
      if (error instanceof CodedError) {
        if (error.code === 'auth') hint = 'Add a key with /keys, or set the provider environment variable.';
        else if (error.code === 'rate_limit') hint = 'Wait a moment and retry, or switch models with /model.';
        else if (error.code === 'network') hint = 'Check your connection or the provider base URL in ~/.coded/config.json.';
        else if (error.code === 'config') hint = 'Run `coded doctor` to inspect the configuration.';
      }
      addItem({ id: uid('e'), type: 'error', text: message, hint });
      if (error instanceof CodedError && (error.code === 'auth' || error.code === 'config')) {
        const provider = parseModelRef(modelRef).provider;
        setOverlay({ kind: 'setup', provider });
      }
    },
    [addItem, modelRef],
  );

  const confirm = useCallback<ConfirmFn>((request) => {
    return new Promise<PermissionAnswer>((resolve) => {
      resolverRef.current = resolve;
      setPermission(request);
      setStatus('permission');
    });
  }, []);

  const answerPermission = useCallback((answer: PermissionAnswer) => {
    const resolve = resolverRef.current;
    resolverRef.current = null;
    setPermission(null);
    setStatus((current) => (current === 'permission' ? 'thinking' : current));
    resolve?.(answer);
  }, []);

  const makeAgent = useCallback(
    (cfg: CodedConfig, ref: string, activeMode: ModeDefinition, messages: ChatMessage[]): Agent => {
      const registry = new ProviderRegistry(cfg);
      const resolved = registry.resolve(ref);
      return new Agent({
        workspace: props.workspace,
        provider: resolved.provider,
        providerId: resolved.providerId,
        model: resolved.model,
        config: cfg,
        mode: activeMode,
        confirm,
        messages,
        contextWindow: resolved.contextWindow,
        yolo: props.yolo,
      });
    },
    [confirm, props.workspace, props.yolo],
  );

  const ensureAgent = useCallback((): Agent | null => {
    if (agentRef.current) return agentRef.current;
    try {
      const agent = makeAgent(config, modelRef, mode, messagesRef.current);
      agentRef.current = agent;
      return agent;
    } catch (error) {
      addError(error);
      return null;
    }
  }, [addError, config, makeAgent, mode, modelRef]);

  useEffect(() => {
    let cancelled = false;
    fg('**/*', {
      cwd: props.workspace,
      ignore: FILE_IGNORES,
      onlyFiles: true,
      dot: false,
      followSymbolicLinks: false,
    })
      .then((entries) => {
        if (!cancelled) setFiles(entries.sort().slice(0, 4000));
      })
      .catch(() => {
        // File completion is optional.
      });
    return () => {
      cancelled = true;
    };
  }, [props.workspace]);

  useEffect(() => {
    return () => {
      abortRef.current?.abort();
      resolverRef.current?.('deny');
    };
  }, []);

  // Welcome panel: recent sessions + git status, shown once on a fresh start.
  useEffect(() => {
    if (props.resume || props.initialPrompt) return;
    try {
      const status = execFileSync('git', ['status', '--short', '--branch'], {
        cwd: props.workspace,
        encoding: 'utf8',
        timeout: 2000,
        stdio: ['ignore', 'pipe', 'ignore'],
      })
        .trim()
        .split('\n')
        .filter(Boolean)
        .slice(0, 4);
      if (status.length > 0) addNotice(`Git durumu:\n${status.map((line) => `· ${line}`).join('\n')}`);
    } catch {
      // Not a git repo — stay quiet.
    }
    void (async () => {
      try {
        const sessions = await new SessionStore(props.workspace).list();
        const recent = sessions.slice(0, 3);
        if (recent.length > 0) {
          const lines = recent.map((session) => `· ${session.title} (/resume ${session.id.slice(0, 8)}…)`);
          addNotice(`Son oturumlar:\n${lines.join('\n')}`);
        }
      } catch {
        // Best effort.
      }
    })();
    // Only on mount.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const persist = useCallback(
    async (agent: Agent) => {
      try {
        const store = new SessionStore(props.workspace);
        const firstUser = agent.messages.find((message) => message.role === 'user');
        const title =
          firstUser && firstUser.role === 'user'
            ? firstUser.content.replace(/\s+/g, ' ').slice(0, 64)
            : 'Untitled session';
        const meta = await store.save(agent.messages, {
          id: sessionIdRef.current,
          title,
          model: modelRef,
          mode: mode.id,
          usage: agent.usage,
        });
        sessionIdRef.current = meta.id;
      } catch {
        // Session persistence is best effort.
      }
    },
    [mode.id, modelRef, props.workspace],
  );

  const send = useCallback(
    async (text: string) => {
      if (busyRef.current) return;
      const agent = ensureAgent();
      if (!agent) return;

      busyRef.current = true;
      setBusy(true);
      setTokPerSec(0);
      turnStartedRef.current = Date.now();
      turnStartUsageRef.current = { ...tokens, at: Date.now() };
      turnOutputCharsRef.current = 0;
      addItem({ id: uid('u'), type: 'user', text, at: Date.now() });
      setScrollBack(0);
      setHistory((current) => [...current, text]);
      setInputValue('');
      setStatus('thinking');

      const controller = new AbortController();
      abortRef.current = controller;
      let streamId = '';

      try {
        for await (const event of agent.run(text, controller.signal)) {
          switch (event.type) {
            case 'assistant-start': {
              streamId = uid('a');
              setStreaming({ id: streamId, text: '' });
              setStatus('streaming');
              break;
            }
            case 'text': {
              const delta = event.delta ?? '';
              turnOutputCharsRef.current += delta.length;
              setStreaming((current) =>
                current ? { id: current.id, text: current.text + delta } : { id: streamId || uid('a'), text: delta },
              );
              // Live throughput estimate from output growth.
              const elapsedSec = Math.max(0.2, (Date.now() - turnStartUsageRef.current.at) / 1000);
              setTokPerSec(Math.round(turnOutputCharsRef.current / 4 / elapsedSec));
              break;
            }
            case 'assistant-end': {
              setStreaming(null);
              const content = event.message?.role === 'assistant' ? event.message.content : '';
              if (content.trim()) {
                addItem({ id: uid('a'), type: 'assistant', text: content, at: Date.now() });
              }
              if (event.message?.role === 'assistant' && event.message.toolCalls?.length) {
                setStatus('tool');
              }
              break;
            }
            case 'tool-start': {
              const call = event.call;
              if (!call) break;
              setRunning((current) => [
                ...current,
                {
                  callId: call.id,
                  name: call.name,
                  summary: summarizeCall(call),
                  startedAt: Date.now(),
                },
              ]);
              setStatus('tool');
              break;
            }
            case 'tool-end': {
              const result = event.result;
              const call = event.call;
              if (!result) break;
              setRunning((current) => current.filter((entry) => entry.callId !== result.toolCallId));
              addItem(toolItemFromResult(result, call));
              const meta = result.metadata ?? {};
              if (typeof meta.durationMs === 'number' && call) {
                setLastTool({ summary: summarizeCall(call), durationMs: meta.durationMs });
              }
              if (pauseAfterToolRef.current) {
                pauseAfterToolRef.current = false;
                abortRef.current?.abort();
                addNotice('Bu araçtan sonra duraklatıldı. Devam etmek için yaz.', 'warning');
              }
              setStatus('thinking');
              break;
            }
            case 'turn-end': {
              if (event.usage) {
                const normalized = normalizeUsage(event.usage);
                const start = turnStartUsageRef.current;
                usageHistoryRef.current.push({
                  inputTokens: Math.max(0, normalized.inputTokens - start.inputTokens),
                  outputTokens: Math.max(0, normalized.outputTokens - start.outputTokens),
                });
                setTokens(normalized);
              }
              break;
            }
            case 'error': {
              if (event.error) addError(event.error);
              break;
            }
            default:
              break;
          }
        }
      } catch (error) {
        addError(error);
      } finally {
        abortRef.current = null;
        busyRef.current = false;
        setBusy(false);
        setStreaming(null);
        setRunning([]);
        setStatus('idle');
        messagesRef.current = [...agent.messages];
        setTokens(agent.usage);
        void persist(agent);
      }
    },
    [addError, addItem, ensureAgent, persist],
  );

  const abort = useCallback(() => {
    if (resolverRef.current) answerPermission('deny');
    abortRef.current?.abort();
    addNotice('Durduruldu.');
  }, [addNotice, answerPermission]);

  const clearAll = useCallback(() => {
    if (busyRef.current) {
      addNotice('Temizlemeden önce geçerli turu durdur.', 'warning');
      return;
    }
    agentRef.current?.reset();
    agentRef.current = null;
    messagesRef.current = [];
    sessionIdRef.current = undefined;
    setItems([bannerItem(props.workspace, modelRef, props.version)]);
    setScrollBack(0);
    setTokens({ inputTokens: 0, outputTokens: 0 });
    setHistory([]);
    setInputValue('');
    stdout.write('\u001b[2J\u001b[3J\u001b[H');
  }, [addNotice, modelRef, props.version, props.workspace, stdout]);

  // Tool detail level is plain state in the dashboard, so no repaint is needed.
  const toggleVerbose = useCallback(() => {
    const next = !verboseRef.current;
    verboseRef.current = next;
    setVerboseTools(next);
    addNotice(
      next ? 'Araç detayları açıldı (Alt+D ile kapat).' : 'Araç detayları kapandı (Alt+D ile aç).',
    );
  }, [addNotice]);

  const switchMode = useCallback(
    (id: string) => {
      if (busyRef.current) {
        addNotice('Mod değiştirmeden önce geçerli turu durdur.', 'warning');
        return;
      }
      const next = listModes(config).find((candidate) => candidate.id === id);
      if (!next) {
        addNotice(`Bilinmeyen mod "${id}". Mevcut: ${listModes(config).map((m) => m.id).join(', ')}`, 'warning');
        return;
      }
      setMode(next);
      agentRef.current?.updateMode(next);
      setOverlay(null);
      addNotice(`Mod: ${next.name} — ${modeDescription(next)}`, 'success');
    },
    [addNotice, config],
  );

  const toggleMode = useCallback(() => {
    switchMode(mode.id === 'build' ? 'plan' : 'build');
  }, [mode.id, switchMode]);

  const switchModel = useCallback(
    (ref: string) => {
      if (busyRef.current) {
        addNotice('Model değiştirmeden önce geçerli turu durdur.', 'warning');
        return;
      }
      try {
        const next = makeAgent(config, ref, mode, messagesRef.current);
        agentRef.current = next;
        setModelRef(ref);
        setOverlay(null);
        addNotice(`Model: ${ref}`, 'success');
      } catch (error) {
        if (error instanceof CodedError && error.code === 'auth') {
          addNotice('Bu sağlayıcı bir API anahtarı gerektiriyor.', 'warning');
          setOverlay({ kind: 'setup', provider: parseModelRef(ref).provider });
          return;
        }
        addNotice(errorMessage(error), 'warning');
      }
    },
    [addNotice, config, makeAgent, mode],
  );

  const openSessions = useCallback(async () => {
    const list = await new SessionStore(props.workspace).list();
    setSessions(list);
    setOverlay({ kind: 'sessions' });
  }, [props.workspace]);

  const loadSession = useCallback(
    async (id: string) => {
      try {
        const data = await new SessionStore(props.workspace).load(id);
        setOverlay(null);
        setModelRef(data.meta.model);
        const nextMode = getMode(config, data.meta.mode);
        setMode(nextMode);
        agentRef.current = null;
        messagesRef.current = data.messages;
        sessionIdRef.current = data.meta.id;
        setItems([
          bannerItem(props.workspace, data.meta.model, props.version),
          ...convertMessages(data.messages),
        ]);
        setScrollBack(0);
        setTokens({
          inputTokens: data.usage?.inputTokens ?? 0,
          outputTokens: data.usage?.outputTokens ?? 0,
        });
        addNotice(`"${data.meta.title}" oturumuna devam ediliyor`, 'success');
      } catch (error) {
        addNotice(errorMessage(error), 'warning');
      }
    },
    [addNotice, config, props.version, props.workspace],
  );

  const handleSetupComplete = useCallback(
    (result: SetupResult) => {
      const nextConfig = loadConfigFromDisk(props.workspace, config);
      setConfig(nextConfig);
      setModelRef(result.modelRef);
      const nextMode = getMode(nextConfig, mode.id);
      setMode(nextMode);
      agentRef.current = null;
      setOverlay(null);
      addNotice(`Bağlandı: ${result.providerId} · ${result.modelRef}`, 'success');
    },
    [addNotice, config, mode.id, props.workspace],
  );

  const handleProviderSaved = useCallback(
    (providerId: string, connected: boolean) => {
      const nextConfig = loadConfigFromDisk(props.workspace, config);
      setConfig(nextConfig);
      agentRef.current = null; // Recreate agent on next use with new provider config
      setOverlay({ kind: 'providers' }); // Stay in providers overlay
      addNotice(
        connected
          ? `Bağlandı: ${providerId} — modeller şimdi /model listesinde görünür`
          : `Bağlantı kesildi: ${providerId}`,
        connected ? 'success' : 'warning',
      );
    },
    [addNotice, config, props.workspace],
  );

  const compact = useCallback(() => {
    const agent = agentRef.current;
    if (!agent || agent.messages.length === 0) {
      addNotice('Henüz sıkıştırılacak bir şey yok.');
      return;
    }
    const kept = agent.retainRecent(8);
    messagesRef.current = [...agent.messages];
    addNotice(`Bağlam ${kept} mesaja sıkıştırıldı.`, 'success');
  }, [addNotice]);

  const runCommand = useCallback(
    (raw: string) => {
      const [name, ...rest] = raw.slice(1).trim().split(/\s+/);
      const arg = rest.join(' ').trim();
      if (name) markUsed(name);
      switch (name) {
        case 'help':
          setOverlay({ kind: 'help' });
          break;
        case 'mode':
          if (arg) switchMode(arg);
          else setOverlay({ kind: 'modes' });
          break;
        case 'theme': {
          const next = arg.toLowerCase();
          if (next === 'dark' || next === 'light') {
            saveTheme(next);
            const updated = loadConfigFromDisk(props.workspace, config);
            setConfig(updated);
            addNotice(`Tema: ${next}`, 'success');
          } else {
            addNotice('Kullanım: /theme dark|light', 'warning');
          }
          break;
        }
        case 'verbose':
          toggleVerbose();
          break;
        case 'fork': {
          const messages = agentRef.current?.messages ?? messagesRef.current;
          if (!messages || messages.length === 0) {
            addNotice('Henüz ayrılacak bir sohbet yok.', 'warning');
            break;
          }
          const current = agentRef.current;
          void (async () => {
            try {
              const store = new SessionStore(props.workspace);
              const meta = await store.save(messages, {
                title: `Fork of ${sessionIdRef.current ?? 'session'}`.slice(0, 64),
                model: modelRef,
                mode: mode.id,
                parentId: sessionIdRef.current,
              });
              sessionIdRef.current = meta.id;
              if (current) messagesRef.current = [...current.messages];
              else messagesRef.current = [...messages];
              addNotice(`"${meta.title}" oturumuna ayrıldı`, 'success');
            } catch (error) {
              addError(error);
            }
          })();
          break;
        }
        case 'model':
          if (arg) switchModel(arg);
          else setOverlay({ kind: 'models' });
          break;
        case 'providers':
        case 'keys':
          setOverlay({ kind: 'providers' });
          break;
        case 'clear':
          clearAll();
          break;
        case 'compact':
          compact();
          break;
        case 'init':
          void send(
            'Analyze this repository and write a concise AGENTS.md at the workspace root. Include the project overview, how to build/run/test, code style and conventions, the key directories, and any gotchas. Keep it under 80 lines. Use write_file.',
          );
          break;
        case 'sessions':
          void openSessions();
          break;
        case 'resume':
          if (arg) void loadSession(arg);
          else void openSessions();
          break;
        case 'usage': {
          const total = tokens.inputTokens + tokens.outputTokens;
          if (total === 0 && usageHistoryRef.current.length === 0) {
            addNotice('Henüz token kullanılmadı.');
            break;
          }
          const cost = estimateCost(modelRef, tokens.inputTokens, tokens.outputTokens);
          const local = /^(local|ollama)\//i.test(modelRef);
          const costLine =
            cost > 0
              ? `~$${cost < 0.01 ? cost.toFixed(4) : cost.toFixed(2)} estimated cost (${modelRef})`
              : local
                ? 'Local model — no API cost'
                : 'Cost estimate unavailable for this model';
          const perTurn = usageHistoryRef.current.map((turn) => turn.outputTokens);
          const lines = [
            `${formatTokens(tokens.inputTokens)} input · ${formatTokens(tokens.outputTokens)} output · ${formatTokens(total)} total`,
            costLine,
            perTurn.length > 1 ? `per-turn output ${sparkline(perTurn)}` : null,
          ].filter(Boolean);
          addNotice(lines.join('\n'));
          break;
        }
        case 'exit':
        case 'quit':
          exit();
          break;
        case undefined:
        case '':
          break;
        default:
          addNotice(`Bilinmeyen komut /${name}. /help yaz.`, 'warning');
      }
    },
    [addNotice, clearAll, compact, exit, loadSession, openSessions, send, switchMode, switchModel, tokens],
  );

  const submit = useCallback(
    (text: string) => {
      setInputValue('');
      if (text.startsWith('/')) {
        runCommand(text);
      } else {
        void send(text);
      }
    },
    [runCommand, send],
  );

  useEffect(() => {
    if (!props.initialPrompt || initialSentRef.current || overlay) return;
    initialSentRef.current = true;
    // Route through submit() so slash commands (/usage, /theme, /mode, …) work too.
    submit(props.initialPrompt);
  }, [props.initialPrompt, overlay, submit]);

  useInput(
    (input, key) => {
      if (permission || overlay) return;
      if (key.ctrl && input === 'c') {
        if (busyRef.current) {
          abort();
        } else if (inputValue.length > 0) {
          setInputValue('');
          setClearSignal((current) => current + 1);
        } else {
          exit();
        }
        return;
      }
      if (key.ctrl && input === 'p') {
        if (busyRef.current) {
          pauseAfterToolRef.current = true;
          addNotice('Geçerli araç bittikten sonra duraklatılacak.', 'warning');
        } else {
          addNotice('Duraklatılacak çalışan bir işlem yok.', 'warning');
        }
        return;
      }
      if (key.ctrl && input === 'l') {
        clearAll();
        return;
      }
      if (key.ctrl && input === 'd') {
        if (!busyRef.current && inputValue.length === 0) exit();
        return;
      }
      if (key.meta && input.toLowerCase() === 'd') {
        toggleVerbose();
        return;
      }
      if (key.pageUp) {
        setScrollBack((current) => current + 3);
        return;
      }
      if (key.pageDown) {
        setScrollBack((current) => Math.max(0, current - 3));
        return;
      }
      // Ctrl+Up / Ctrl+Down as alternative scroll keys
      if (key.ctrl && key.upArrow) {
        setScrollBack((current) => current + 3);
        return;
      }
      if (key.ctrl && key.downArrow) {
        setScrollBack((current) => Math.max(0, current - 3));
        return;
      }
      if (key.meta && input === '2') {
        setOverlay({ kind: 'models' });
        return;
      }
      if (key.meta && input === '3') {
        setOverlay({ kind: 'sessions' });
        return;
      }
      if (key.meta && input === '4') {
        setOverlay({ kind: 'help' });
        return;
      }
      if (key.tab && key.shift) {
        toggleMode();
      }
    },
    { isActive: !permission && !overlay },
  );

  const [models, setModels] = useState<ModelInfo[]>([]);
  const [modelsLoading, setModelsLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    async function loadModels() {
      setModelsLoading(true);
      try {
        const loaded = await listModelsAsync(config.providers, { connectedOnly: true, fetchOpenRouter: true });
        if (!cancelled) setModels(loaded);
      } catch {
        // Fallback to sync list
        if (!cancelled) setModels(listModels(config.providers, { connectedOnly: true }));
      } finally {
        if (!cancelled) setModelsLoading(false);
      }
    }
    loadModels();
    return () => { cancelled = true; };
  }, [config.providers]);

  const modes = useMemo(() => listModes(config), [config]);

  const sidebarVisible = showSidebar && !permission && overlay === null;
  const composerLines = Math.min(6, Math.max(1, inputValue.split('\n').length));
  const mentionActive =
    /(^|\s)@[^\s@]*$/.test(inputValue) ||
    (inputValue.startsWith('/') && !inputValue.slice(1).includes(' '));
  const composerHeight = 4 + (composerLines - 1) + (mentionActive ? 18 : 0);
  const chromeRows = 3 + 1;
  const reserved = permission || overlay ? 0 : composerHeight;
  const mainHeight = Math.max(10, dims.rows - chromeRows - reserved);
  const paneWidth = dims.columns - (sidebarVisible ? 37 : 0);
  const innerWidth = Math.max(24, paneWidth - 2);
  const transcriptWindow = windowItems(items, innerWidth, Math.max(4, mainHeight - 1), scrollBack);

  return (
    <Box flexDirection="column" height={dims.rows} overflow="hidden">
      <Header
        version={props.version}
        model={modelRef}
        mode={mode}
        busy={busy}
        compact={narrow}
        columns={dims.columns}
      />

      <Box flexDirection="row" height={mainHeight}>
        <Box
          flexDirection="column"
          flexGrow={1}
          paddingX={1}
          overflow="hidden"
        >
          {permission ? (
            <PermissionPrompt request={permission} onAnswer={answerPermission} />
          ) : overlay?.kind === 'help' ? (
            <HelpOverlay onClose={() => setOverlay(null)} />
          ) : overlay?.kind === 'models' ? (
            <ModelPicker
              models={models}
              current={modelRef}
              config={config}
              onSelect={switchModel}
              onNeedKey={(provider) => setOverlay({ kind: 'setup', provider })}
              onClose={() => setOverlay(null)}
              loading={modelsLoading}
            />
          ) : overlay?.kind === 'modes' ? (
            <ModePicker
              modes={modes}
              current={mode.id}
              onSelect={switchMode}
              onClose={() => setOverlay(null)}
            />
          ) : overlay?.kind === 'sessions' ? (
            <SessionPicker
              sessions={sessions}
              onSelect={(id) => void loadSession(id)}
              onClose={() => setOverlay(null)}
            />
          ) : overlay?.kind === 'setup' ? (
            <SetupOverlay
              config={config}
              initialProvider={overlay.provider}
              onComplete={handleSetupComplete}
              onCancel={() => setOverlay(null)}
            />
          ) : overlay?.kind === 'providers' ? (
            <ProvidersOverlay
              config={config}
              onSaved={handleProviderSaved}
              onClose={() => setOverlay(null)}
            />
          ) : (
            <>
              {transcriptWindow.hiddenAbove > 0 ? (
                <Text color={theme.faint}>
                  ↑ {transcriptWindow.hiddenAbove} önceki mesaj · PgUp
                </Text>
              ) : null}
              {transcriptWindow.visible.map((item) => (
                <TranscriptEntry key={item.id} item={item} verbose={verboseTools} />
              ))}

              {streaming && streaming.text.length > 0 ? (
                <Box marginTop={1} flexDirection="column">
                  <Box>
                    <Text color={theme.accent} bold>
                      ◈{' '}
                    </Text>
                    <Text color={theme.text} bold>
                      Coded
                    </Text>
                    <Text color={theme.accent}> {spinner}</Text>
                  </Box>
                  <Markdown text={`${streaming.text}▍`} />
                </Box>
              ) : null}

              {running.map((tool) => {
                const progress = Math.floor((tick / 120) % 20);
                return (
                  <Box
                    key={tool.callId}
                    marginTop={1}
                    borderStyle="round"
                    borderColor={theme.accentDim}
                    paddingX={1}
                    flexDirection="column"
                  >
                    <Box justifyContent="space-between">
                      <Box>
                        <Text color={theme.accent}>{spinner} </Text>
                        <Text color={theme.text}>{tool.summary}</Text>
                      </Box>
                      <Text color={theme.faint}>{formatElapsed(tick - tool.startedAt)}</Text>
                    </Box>
                    <Text>
                      <Text color={theme.accent}>{'▰'.repeat(progress)}</Text>
                      <Text color={theme.line}>{'▱'.repeat(20 - progress)}</Text>
                    </Text>
                  </Box>
                );
              })}

              {transcriptWindow.scrolled ? (
                <Text color={theme.faint}>PgDn en sona ↓</Text>
              ) : null}
            </>
          )}
        </Box>

        {sidebarVisible ? (
          <Sidebar
            info={info}
            resources={resources}
            mode={mode}
            model={modelRef}
            inputTokens={tokens.inputTokens}
            outputTokens={tokens.outputTokens}
            contextBudget={config.limits.contextTokens}
            height={mainHeight}
          />
        ) : null}
      </Box>

      {permission || overlay ? null : (
        <PromptInput
          value={inputValue}
          onChange={setInputValue}
          onSubmit={submit}
          disabled={busy}
          files={files}
          history={history}
          clearSignal={clearSignal}
          workspace={props.workspace}
        />
      )}

      <StatusBar
        mode={mode}
        model={modelRef}
        inputTokens={tokens.inputTokens}
        outputTokens={tokens.outputTokens}
        busy={busy}
        status={status}
        running={running[running.length - 1]}
        elapsedMs={elapsed}
        spinner={spinner}
        tokPerSec={busy ? tokPerSec : undefined}
        contextBudget={config.limits.contextTokens}
        lastTool={busy ? undefined : lastTool}
        compact={narrow}
        columns={dims.columns}
        projectName={info.name}
        stackLabel={info.technologies
          .slice(0, 2)
          .map((tech) => tech.name)
          .join(' · ')}
      />
    </Box>
  );
}

function initialItems(props: AppProps): TranscriptItem[] {
  const banner = bannerItem(props.workspace, props.modelRef, props.version);
  if (!props.resume) return [banner];
  return [banner, ...convertMessages(props.resume.messages)];
}

function bannerItem(workspace: string, model: string, version: string): TranscriptItem {
  return { id: `banner-${Date.now()}`, type: 'banner', workspace, model, version };
}

function convertMessages(messages: ChatMessage[]): TranscriptItem[] {
  const items: TranscriptItem[] = [];
  const calls = new Map<string, ToolCall>();
  let index = 0;
  for (const message of messages) {
    const id = `resume-${index}`;
    if (message.role === 'user') {
      items.push({ id, type: 'user', text: message.content });
    } else if (message.role === 'assistant') {
      for (const call of message.toolCalls ?? []) calls.set(call.id, call);
      if (message.content.trim()) items.push({ id, type: 'assistant', text: message.content });
    } else {
      const call = calls.get(message.result.toolCallId);
      items.push({
        id,
        type: 'tool',
        callId: message.result.toolCallId,
        name: message.result.name,
        summary: call ? summarizeCall(call) : message.result.name,
        status: message.result.isError ? 'error' : 'done',
        output: message.result.content,
      });
    }
    index += 1;
  }
  return items;
}

function toolItemFromResult(result: ToolResult, call: ToolCall | undefined): TranscriptItem {
  const metadata = result.metadata ?? {};
  return {
    id: uid('t'),
    type: 'tool',
    callId: result.toolCallId,
    name: result.name,
    summary: call ? summarizeCall(call) : result.name,
    status: result.isError ? 'error' : 'done',
    output: result.content,
    diff: typeof metadata.diff === 'string' ? metadata.diff : undefined,
    stats: toolStats(result),
    durationMs: typeof metadata.durationMs === 'number' ? metadata.durationMs : undefined,
    at: Date.now(),
  };
}

function readDims(stdout: unknown): { columns: number; rows: number } {
  const stream = stdout as { columns?: number; rows?: number };
  return { columns: stream.columns ?? 100, rows: stream.rows ?? 30 };
}

function useTick(active: boolean): number {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    if (!active) {
      setNow(Date.now());
      return;
    }
    const timer = setInterval(() => setNow(Date.now()), 200);
    return () => clearInterval(timer);
  }, [active]);
  return now;
}

function formatElapsed(ms: number): string {
  if (ms < 1000) return `${Math.max(0, Math.round(ms))}ms`;
  return `${(ms / 1000).toFixed(1)}s`;
}

function normalizeUsage(usage: { inputTokens?: number; outputTokens?: number }): {
  inputTokens: number;
  outputTokens: number;
} {
  return { inputTokens: usage.inputTokens ?? 0, outputTokens: usage.outputTokens ?? 0 };
}

function loadConfigFromDisk(workspace: string, fallback: CodedConfig): CodedConfig {
  try {
    return loadConfig({ workspace });
  } catch {
    return fallback;
  }
}
