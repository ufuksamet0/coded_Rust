interface StatusBarProps {
  mode: { id: string; name: string; description: string } | null;
  model: string;
  tokens: { inputTokens: number; outputTokens: number };
  status: 'idle' | 'thinking' | 'streaming' | 'tool' | 'permission';
  busy: boolean;
  contextTokens: number;
  tokPerSec: number;
  lastTool?: { summary: string; durationMs: number };
}

export function StatusBar({
  mode,
  model,
  tokens,
  status,
  busy,
  contextTokens,
  tokPerSec,
  lastTool,
}: StatusBarProps) {
  const totalTokens = tokens.inputTokens + tokens.outputTokens;
  const contextPct = contextTokens > 0 ? Math.min(100, (totalTokens / contextTokens) * 100) : 0;
  const statusLabels: Record<string, string> = {
    idle: 'Ready',
    thinking: 'Thinking...',
    streaming: 'Streaming',
    tool: 'Running tool',
    permission: 'Waiting for approval',
  };

  return (
    <div className="status-bar">
      <div className="status-left">
        {mode && (
          <span className={`mode-badge ${mode.id}`}>
            {mode.name}
          </span>
        )}
        <span className="model-badge">{model}</span>
      </div>
      <div className="status-center">
        <span className={`status-indicator ${status}${busy ? ' busy' : ''}`}>
          <span className="status-dot"></span>
          {busy && status === 'idle' ? 'Working...' : statusLabels[status] || status}
        </span>
        {status === 'streaming' && tokPerSec > 0 && (
          <span className="tok-rate">{tokPerSec} tok/s</span>
        )}
      </div>
      <div className="status-right">
        {totalTokens > 0 && (
          <span className="tokens">
            {formatTokens(tokens.inputTokens)} in · {formatTokens(tokens.outputTokens)} out
          </span>
        )}
        {totalTokens > 0 && (
          <span className="ctx" title={`${totalTokens} of ${contextTokens} context tokens`}>
            ctx {formatTokens(totalTokens)}/{formatTokens(contextTokens)}
            <span className="ctx-track">
              <span className="ctx-fill" style={{ width: `${contextPct}%` }} />
            </span>
          </span>
        )}
        {lastTool && (
          <span className="last-tool">
            {lastTool.summary} · {formatElapsed(lastTool.durationMs)}
          </span>
        )}
        <span className="shortcuts">
          <kbd>↵</kbd> Send · <kbd>⇧↵</kbd> New line · <kbd>/</kbd> Commands · <kbd>@</kbd> Files
        </span>
      </div>
    </div>
  );
}

function formatTokens(n: number): string {
  if (n >= 1000000) return `${(n / 1000000).toFixed(1)}M`;
  if (n >= 1000) return `${(n / 1000).toFixed(1)}k`;
  return String(n);
}

function formatElapsed(ms: number): string {
  if (ms < 1000) return `${ms}ms`;
  return `${(ms / 1000).toFixed(1)}s`;
}
