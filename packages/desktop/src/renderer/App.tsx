import { useState, useEffect, useCallback, useRef } from 'react';
import { api, type DesktopAgentEvent, type SessionListItem } from './api';
import { Transcript } from './components/Transcript';
import { InputArea } from './components/InputArea';
import { StatusBar } from './components/StatusBar';
import { Sidebar } from './components/Sidebar';
import { PermissionModal } from './components/PermissionModal';
import { SettingsModal } from './components/SettingsModal';
import { WelcomeScreen } from './components/WelcomeScreen';
import { applyDocumentTheme } from './theme-sync';
import { SessionListModal } from './components/SessionListModal';
import { ModelPickerModal } from './components/ModelPickerModal';
import { ModePickerModal } from './components/ModePickerModal';
import type { ChatMessage, CodedConfig, ModeDefinition } from '@coded/core';

export interface TranscriptItem {
  id: string;
  type: 'user' | 'assistant' | 'tool' | 'notice' | 'error' | 'banner';
  text?: string;
  callId?: string;
  name?: string;
  summary?: string;
  status?: 'done' | 'error';
  output?: string;
  diff?: string;
  stats?: string;
  durationMs?: number;
  tone?: 'info' | 'success' | 'warning';
  hint?: string;
  workspace?: string;
  model?: string;
  version?: string;
}

export interface PermissionRequestState {
  tool: string;
  category: string;
  input: Record<string, unknown>;
  summary: string;
  diff?: string;
  reason?: string;
  warning?: string;
}

type OverlayType = 'settings' | 'sessions' | 'models' | 'modes' | null;

const PROJECT_CONFIG_TEMPLATE = `{
  "$schema": "https://coded.dev/config.schema.json",
  "permissions": {
    "allow": [],
    "deny": []
  },
  "limits": {
    "maxSteps": 40
  }
}
`;

function normalizeUsage(usage?: { inputTokens?: number; outputTokens?: number }): {
  inputTokens: number;
  outputTokens: number;
} {
  return { inputTokens: usage?.inputTokens ?? 0, outputTokens: usage?.outputTokens ?? 0 };
}

export function App() {
  const [workspace, setWorkspace] = useState<string>('');
  const [config, setConfig] = useState<CodedConfig | null>(null);
  const [modelRef, setModelRef] = useState('anthropic/claude-sonnet-4-5');
  const [mode, setMode] = useState<ModeDefinition | null>(null);
  const [items, setItems] = useState<TranscriptItem[]>([]);
  const [streaming, setStreaming] = useState<{ id: string; text: string } | null>(null);
  const [runningTools, setRunningTools] = useState<Array<{ callId: string; name: string; summary: string; startedAt: number }>>([]);
  const [status, setStatus] = useState<'idle' | 'thinking' | 'streaming' | 'tool' | 'permission'>('idle');
  const [busy, setBusy] = useState(false);
  const [tokens, setTokens] = useState({ inputTokens: 0, outputTokens: 0 });
  const [tokPerSec, setTokPerSec] = useState(0);
  const [lastTool, setLastTool] = useState<{ summary: string; durationMs: number } | undefined>(undefined);
  const turnStartedAtRef = useRef(Date.now());
  const streamedCharsRef = useRef(0);
  const [overlay, setOverlay] = useState<OverlayType>(null);
  const [permissionRequest, setPermissionRequest] = useState<PermissionRequestState | null>(null);
  const [agentId, setAgentId] = useState<number | null>(null);
  const [recentWorkspaces, setRecentWorkspaces] = useState<string[]>([]);
  const [sessions, setSessions] = useState<SessionListItem[]>([]);
  const [sessionsLoading, setSessionsLoading] = useState(false);
  const [showWelcome, setShowWelcome] = useState(true);
  const [inputValue, setInputValue] = useState('');

  const addItem = useCallback((item: TranscriptItem) => {
    setItems((current) => [...current, item]);
  }, []);

  const addError = useCallback(
    (error: unknown) => {
      const message = error instanceof Error ? error.message : String(error);
      addItem({ id: `error-${Date.now()}`, type: 'error', text: message });
    },
    [addItem],
  );

  const applyConfig = useCallback((loadedConfig: CodedConfig) => {
    setConfig(loadedConfig);
    applyDocumentTheme(loadedConfig.ui.theme);
  }, []);

  const loadConfigAndInit = useCallback(
    async (ws: string) => {
      try {
        const loadedConfig = (await api.loadConfig(ws)) as CodedConfig;
        applyConfig(loadedConfig);
        setWorkspace(ws);
        const recent = await api.getRecentWorkspaces();
        setRecentWorkspaces(recent);
        await api.addRecentWorkspace(ws);

        const builtIn: ModeDefinition = {
          id: 'build',
          name: 'Build',
          description: 'Full agent: reads, writes and runs commands',
          prompt: '',
          tools: '*',
          permissions: { read: 'allow', write: 'allow', shell: 'ask', network: 'allow' },
          autoAllow: [],
        };
        setMode(builtIn);

        const handle = await api.agent.create({
          workspace: ws,
          modelRef,
          modeId: 'build',
          config: loadedConfig,
          yolo: false,
          autoApprove: false,
        });
        setAgentId(handle.id);

        setItems([{ id: `banner-${Date.now()}`, type: 'banner', workspace: ws, model: modelRef, version: '0.1.0' }]);
        setShowWelcome(false);
      } catch (error) {
        // eslint-disable-next-line no-console
        console.error('Failed to load config:', error);
        addError(error);
      }
    },
    [addError, applyConfig, modelRef],
  );

  useEffect(() => {
    if (!agentId) return undefined;
    const unsubscribe = api.agent.onEvent(agentId, (event: DesktopAgentEvent) => {
      switch (event.type) {
        case 'turn_start':
          setStatus('thinking');
          setBusy(true);
          setTokPerSec(0);
          turnStartedAtRef.current = Date.now();
          streamedCharsRef.current = 0;
          break;
        case 'assistant_start':
          setStreaming({ id: `stream-${Date.now()}`, text: '' });
          setStatus('streaming');
          break;
        case 'text':
          streamedCharsRef.current += (event.delta ?? '').length;
          setStreaming((current) =>
            current ? { id: current.id, text: current.text + (event.delta ?? '') } : null,
          );
          {
            const seconds = (Date.now() - turnStartedAtRef.current) / 1000;
            // ~4 characters per token is the same estimate the TUI uses.
            const estimate = seconds > 0.4 ? streamedCharsRef.current / 4 / seconds : 0;
            if (estimate > 0) setTokPerSec(Math.round(estimate));
          }
          break;
        case 'assistant_end':
          setStreaming(null);
          if (event.content?.trim()) {
            addItem({ id: `assistant-${Date.now()}`, type: 'assistant', text: event.content });
          }
          break;
        case 'tool_start':
          if (event.id) {
            const callId = event.id;
            const name = event.name ?? '';
            setRunningTools((current) => [
              ...current,
              { callId, name, summary: summarizeCall(name, event.input), startedAt: Date.now() },
            ]);
            setStatus('tool');
          }
          break;
        case 'tool_end':
          if (event.id) {
            const callId = event.id;
            setRunningTools((current) => current.filter((t) => t.callId !== callId));
            const summary = summarizeCall(event.name ?? '', event.input);
            const durationMs =
              typeof event.metadata?.durationMs === 'number'
                ? (event.metadata.durationMs as number)
                : undefined;
            if (durationMs !== undefined) setLastTool({ summary, durationMs });
            addItem({
              id: `tool-${Date.now()}`,
              type: 'tool',
              callId,
              name: event.name ?? '',
              summary,
              status: event.isError ? 'error' : 'done',
              output: event.content,
              diff: typeof event.metadata?.diff === 'string' ? (event.metadata.diff as string) : undefined,
              stats: toolStats(event.metadata),
              durationMs,
            });
            setStatus('thinking');
          }
          break;
        case 'turn_end':
          if (event.usage) setTokens(normalizeUsage(event.usage));
          setBusy(false);
          setStatus('idle');
          break;
        case 'error':
          addError(new Error(event.error ?? 'Unknown error'));
          setBusy(false);
          setStatus('idle');
          break;
        case 'permission':
          setPermissionRequest(event.request);
          setStatus('permission');
          break;
        default:
          break;
      }
    });
    return unsubscribe;
  }, [agentId, addItem, addError]);

  const send = async (text: string) => {
    if (!agentId || busy) return;
    addItem({ id: `user-${Date.now()}`, type: 'user', text });
    setBusy(true);
    setStatus('thinking');
    try {
      await api.agent.run(agentId, text);
    } catch (error) {
      addError(error);
      setBusy(false);
      setStatus('idle');
    }
  };

  const answerPermission = (answer: 'allow' | 'always' | 'deny') => {
    if (agentId) {
      api.agent.answerPermission(agentId, answer);
    }
    setPermissionRequest(null);
  };

  const handleNewWorkspace = async () => {
    const ws = await api.pickWorkspace();
    if (ws) {
      await loadConfigAndInit(ws);
    }
  };

  const handleCreateProject = async () => {
    const ws = await api.pickWorkspace();
    if (!ws) return;
    try {
      await api.fs.write(ws, '.coded/config.json', PROJECT_CONFIG_TEMPLATE);
    } catch {
      // Config may already exist — continue anyway.
    }
    await loadConfigAndInit(ws);
  };

  useEffect(() => {
    if (!showWelcome) return undefined;
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'o') {
        e.preventDefault();
        void handleNewWorkspace();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'n') {
        e.preventDefault();
        void handleCreateProject();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [showWelcome, workspace]);

  const handleOpenRecent = async (ws: string) => {
    await loadConfigAndInit(ws);
  };

  const openSessions = async () => {
    if (!workspace) return;
    setSessionsLoading(true);
    try {
      setSessions(await api.listSessions(workspace));
    } catch (error) {
      addError(error);
    } finally {
      setSessionsLoading(false);
    }
    setOverlay('sessions');
  };

  const resumeSession = async (id: string) => {
    if (!workspace) return;
    try {
      const data = (await api.loadSession(workspace, id)) as {
        meta: { model: string; mode: string; title: string };
        messages: ChatMessage[];
      };
      setOverlay(null);
      setModelRef(data.meta.model);
      setItems([
        { id: `banner-${Date.now()}`, type: 'banner', workspace, model: data.meta.model, version: '0.1.0' },
        ...convertMessages(data.messages),
      ]);
      addItem({ id: `notice-${Date.now()}`, type: 'notice', text: `Resumed "${data.meta.title}"`, tone: 'success' });
    } catch (error) {
      addError(error);
    }
  };

  if (showWelcome || !workspace) {
    return (
      <WelcomeScreen
        recentWorkspaces={recentWorkspaces}
        onNewWorkspace={handleNewWorkspace}
        onCreateProject={handleCreateProject}
        onOpenRecent={handleOpenRecent}
      />
    );
  }

  return (
    <div className="app">
      <Sidebar
        workspace={workspace}
        modelRef={modelRef}
        mode={mode}
        onNewWorkspace={handleNewWorkspace}
        onOpenSettings={() => setOverlay('settings')}
        onOpenSessions={() => void openSessions()}
        onOpenModels={() => setOverlay('models')}
        onOpenModes={() => setOverlay('modes')}
      />
      <div className="main-content">
        <Transcript
          items={items}
          streaming={streaming}
          runningTools={runningTools}
          busy={busy}
        />
        <StatusBar
          mode={mode}
          model={modelRef}
          tokens={tokens}
          status={status}
          busy={busy}
          contextTokens={config?.limits.contextTokens ?? 128000}
          tokPerSec={tokPerSec}
          lastTool={lastTool}
        />
        <InputArea
          value={inputValue}
          onChange={setInputValue}
          onSubmit={send}
          disabled={busy || status === 'permission'}
          placeholder={status === 'permission' ? 'Waiting for permission...' : 'Describe a change, ask about the code, or type / for commands'}
        />
      </div>

      {overlay === 'settings' && (
        <SettingsModal
          config={config}
          onClose={() => setOverlay(null)}
          onSaved={async () => {
            if (workspace) {
              const reloaded = (await api.loadConfig(workspace)) as CodedConfig;
              applyConfig(reloaded);
            }
            setOverlay(null);
          }}
        />
      )}
      {overlay === 'sessions' && (
        <SessionListModal
          sessions={sessions}
          loading={sessionsLoading}
          onResume={(id) => void resumeSession(id)}
          onClose={() => setOverlay(null)}
        />
      )}
      {overlay === 'models' && workspace && (
        <ModelPickerModal
          current={modelRef}
          workspace={workspace}
          onSelect={(ref) => {
            setModelRef(ref);
            setOverlay(null);
          }}
          onClose={() => setOverlay(null)}
        />
      )}
      {overlay === 'modes' && (
        <ModePickerModal
          config={config}
          current={mode?.id}
          onSelect={(next) => {
            setMode(next);
            if (agentId) void api.agent.updateMode(agentId, next);
            setOverlay(null);
          }}
          onClose={() => setOverlay(null)}
        />
      )}
      {permissionRequest && (
        <PermissionModal
          request={permissionRequest}
          onAnswer={answerPermission}
        />
      )}
    </div>
  );
}

function convertMessages(messages: ChatMessage[]): TranscriptItem[] {
  const items: TranscriptItem[] = [];
  messages.forEach((message, index) => {
    const id = `resume-${index}`;
    if (message.role === 'user') {
      items.push({ id, type: 'user', text: message.content });
    } else if (message.role === 'assistant') {
      if (message.content.trim()) items.push({ id, type: 'assistant', text: message.content });
    } else {
      items.push({
        id,
        type: 'tool',
        callId: message.result.toolCallId,
        name: message.result.name,
        summary: message.result.name,
        status: message.result.isError ? 'error' : 'done',
        output: message.result.content,
      });
    }
  });
  return items;
}

function summarizeCall(name: string, input?: Record<string, unknown>): string {
  if (!input) return name;
  switch (name) {
    case 'read_file':
    case 'write_file':
    case 'edit_file':
      return `${name} ${typeof input.path === 'string' ? input.path : ''}`.trim();
    case 'list_dir':
      return `list_dir ${typeof input.path === 'string' ? input.path : '.'}`;
    case 'glob':
      return `glob ${typeof input.pattern === 'string' ? input.pattern : ''}`;
    case 'grep':
      return `grep ${typeof input.pattern === 'string' ? input.pattern : ''}`;
    case 'run_command': {
      const cmd = typeof input.command === 'string' ? input.command : '';
      return `$ ${cmd.length > 80 ? `${cmd.slice(0, 77)}...` : cmd}`;
    }
    default:
      return name;
  }
}

function toolStats(metadata?: Record<string, unknown>): string | undefined {
  if (!metadata) return undefined;
  if (typeof metadata.added === 'number' || typeof metadata.removed === 'number') {
    return `+${(metadata.added as number) ?? 0} −${(metadata.removed as number) ?? 0}`;
  }
  if (typeof metadata.exitCode === 'number') return `exit ${metadata.exitCode}`;
  if (typeof metadata.count === 'number') return `${metadata.count} matches`;
  return undefined;
}
