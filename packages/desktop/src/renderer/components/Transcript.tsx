import { useState } from 'react';
import { Markdown } from './Markdown';

interface TranscriptItem {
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

interface TranscriptProps {
  items: TranscriptItem[];
  streaming: { id: string; text: string } | null;
  runningTools: Array<{ callId: string; name: string; summary: string; startedAt: number }>;
  busy: boolean;
}

export function Transcript({ items, streaming, runningTools, busy }: TranscriptProps) {
  return (
    <div className="transcript" role="log" aria-live="polite">
      {items.map((item) => (
        <TranscriptEntry key={item.id} item={item} />
      ))}
      {streaming && (
        <div className="streaming-message">
          <Markdown text={`${streaming.text}▌`} />
        </div>
      )}
      {runningTools.map((tool) => (
        <div key={tool.callId} className="running-tool">
          <span className="spinner">⠋</span>
          <span className="tool-summary">{tool.summary}</span>
          <span className="tool-time">{formatElapsed(Date.now() - tool.startedAt)}</span>
        </div>
      ))}
      {busy && !streaming && runningTools.length === 0 && (
        <div className="thinking-indicator">
          <span className="spinner">⠋</span>
          <span>Thinking...</span>
        </div>
      )}
    </div>
  );
}

function TranscriptEntry({ item }: { item: TranscriptItem }) {
  switch (item.type) {
    case 'banner':
      return (
        <div className="banner">
          <div className="banner-logo">Coded</div>
          <div className="banner-info">
            <span>{item.workspace}</span>
            <span className="separator">·</span>
            <span>{item.model}</span>
            <span className="separator">·</span>
            <span>v{item.version}</span>
          </div>
        </div>
      );
    case 'user':
      return (
        <div className="message user">
          <div className="message-header">
            <span className="role">You</span>
          </div>
          <div className="message-content">
            <Markdown text={item.text || ''} />
          </div>
        </div>
      );
    case 'assistant':
      return (
        <div className="message assistant">
          <div className="message-header">
            <span className="role">Assistant</span>
          </div>
          <div className="message-content">
            <Markdown text={item.text || ''} />
          </div>
        </div>
      );
    case 'tool':
      return <ToolItem item={item} />;
    case 'notice':
      return (
        <div className={`notice ${item.tone || 'info'}`}>
          {item.text}
        </div>
      );
    case 'error':
      return (
        <div className="error-message">
          <span className="error-icon">⚠</span>
          <span className="error-text">{item.text}</span>
          {item.hint && <span className="error-hint">{item.hint}</span>}
        </div>
      );
    default:
      return null;
  }
}

function ToolItem({ item }: { item: TranscriptItem }) {
  const [expanded, setExpanded] = useState(false);
  const output = item.output && !item.diff ? item.output : undefined;
  const lineCount = output ? output.replace(/\r/g, '').split('\n').length : 0;
  const hidden = lineCount > (expanded ? 300 : 8);

  return (
    <div className={`tool-result ${item.status}`}>
      <div className="tool-header">
        <span className="tool-name">{item.name}</span>
        <span className="tool-summary">{item.summary}</span>
        {item.stats && <span className="tool-stats">{item.stats}</span>}
        {item.durationMs !== undefined && (
          <span className="tool-time">{formatElapsed(item.durationMs)}</span>
        )}
        <span className={`tool-status ${item.status}`}>
          {item.status === 'error' ? '✗' : '✓'}
        </span>
      </div>
      {item.diff && (
        <div className="tool-diff">
          <DiffView diff={item.diff} />
        </div>
      )}
      {output && (
        <div className="tool-output">
          <pre>{clipOutput(output, expanded ? 300 : 8)}</pre>
          {(hidden || expanded) && (
            <button className="tool-toggle" onClick={() => setExpanded((current) => !current)}>
              {expanded ? 'Collapse output' : `Show ${lineCount - 8} more lines`}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

function DiffView({ diff }: { diff: string }) {
  const rows = diff.replace(/\r/g, '').split('\n').slice(0, 60);
  const total = diff.replace(/\r/g, '').split('\n').length;
  const paired = pairChanges(rows);
  return (
    <pre className="diff">
      {paired.map((row, i) => (
        <span key={i} className={getDiffLineClass(row.text)}>
          {row.changed ? (
            <>
              {row.before}
              <span className="diff-word">{row.changed}</span>
              {row.after}
              {'\n'}
            </>
          ) : (
            <>
              {row.text}
              {'\n'}
            </>
          )}
        </span>
      ))}
      {total > 60 && <span className="diff-context">… {total - 60} more lines</span>}
    </pre>
  );
}

interface PairedRow {
  text: string;
  before?: string;
  changed?: string;
  after?: string;
}

function pairChanges(rows: string[]): PairedRow[] {
  const out: PairedRow[] = [];
  let i = 0;
  while (i < rows.length) {
    const line = rows[i]!;
    if (line.startsWith('-') && i + 1 < rows.length && rows[i + 1]!.startsWith('+')) {
      const removed = line.slice(1);
      const added = rows[i + 1]!.slice(1);
      out.push({ text: line, ...splitChanged(removed, added) });
      out.push({ text: rows[i + 1]!, ...splitChanged(added, removed) });
      i += 2;
    } else {
      out.push({ text: line });
      i += 1;
    }
  }
  return out;
}

function splitChanged(text: string, other: string): { before: string; changed: string; after: string } | {} {
  let prefix = 0;
  const maxPrefix = Math.min(text.length, other.length);
  while (prefix < maxPrefix && text[prefix] === other[prefix]) prefix += 1;
  let suffix = 0;
  while (
    suffix < text.length - prefix &&
    suffix < other.length - prefix &&
    text[text.length - 1 - suffix] === other[other.length - 1 - suffix]
  ) {
    suffix += 1;
  }
  const changed = text.slice(prefix, text.length - suffix);
  if (!changed || changed.length === text.length) return {};
  return { before: text.slice(0, prefix), changed, after: text.slice(text.length - suffix) };
}

function clipOutput(output: string, limit: number): string {
  const lines = output.replace(/\r/g, '').split('\n');
  if (lines.length <= limit) return lines.join('\n');
  return lines.slice(0, limit).join('\n');
}

function getDiffLineClass(line: string): string {
  if (line.startsWith('+')) return 'diff-add';
  if (line.startsWith('-')) return 'diff-remove';
  if (line.startsWith('@')) return 'diff-hunk';
  return 'diff-context';
}

function formatElapsed(ms: number): string {
  if (ms < 1000) return `${ms}ms`;
  return `${(ms / 1000).toFixed(1)}s`;
}