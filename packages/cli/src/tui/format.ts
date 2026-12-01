import type { ToolCall, ToolResult } from '@coded/core';

export function summarizeCall(call: ToolCall): string {
  const input = call.input ?? {};
  const path = typeof input.path === 'string' ? input.path : '';
  switch (call.name) {
    case 'read_file':
      return `Oku ${path}`;
    case 'write_file':
      return `Yaz ${path}`;
    case 'edit_file':
      return `Düzenle ${path}`;
    case 'list_dir':
      return `Listele ${path || '.'}`;
    case 'glob':
      return `Bul ${String(input.pattern ?? '')}`;
    case 'grep':
      return `Ara /${String(input.pattern ?? '')}/`;
    case 'run_command': {
      const command = String(input.command ?? '');
      return `$ ${command.length > 70 ? `${command.slice(0, 67)}…` : command}`;
    }
    default:
      return call.name;
  }
}

const WARNING_LABELS: Record<string, string> = {
  'deletes files recursively': 'dosyaları özyinelemeli siler',
  'runs with elevated privileges': 'yükseltilmiş yetkilerle çalışır',
  'formats a filesystem': 'bir dosya sistemini biçimlendirir',
  'writes raw disk data': 'ham disk verisi yazar',
  'rewrites or publishes git history': 'git geçmişini değiştirir veya yayınlar',
  'publishes a package': 'bir paket yayınlar',
  'drops database objects': 'veritabanı nesnelerini siler',
  'contains a fork bomb': 'fork bomb içerir',
  'writes directly to a disk device': 'doğrudan disk aygıtına yazar',
  'restarts the machine': 'makineyi yeniden başlatır',
};

/** Core summaries are English; the terminal UI speaks Turkish. */
export function localizeSummary(summary: string): string {
  const prefixes: Array<[string, string]> = [
    ['Run: ', 'Çalıştır: '],
    ['Read ', 'Oku '],
    ['Write ', 'Yaz '],
    ['Edit ', 'Düzenle '],
    ['List ', 'Listele '],
    ['Find files matching ', 'Dosya bul '],
    ['Find ', 'Bul '],
    ['Search for ', 'Ara '],
  ];
  for (const [from, to] of prefixes) {
    if (summary.startsWith(from)) return `${to}${summary.slice(from.length)}`;
  }
  return summary;
}

export function localizeReason(reason: string): string {
  if (reason.startsWith('in ')) return `dizin: ${reason.slice(3)}`;
  return reason;
}

export function localizeWarning(warning: string): string {
  const match = /^This command (.+)\. Review it carefully\.$/.exec(warning);
  if (!match) return warning;
  const label = WARNING_LABELS[match[1]!] ?? match[1]!;
  return `Bu komut ${label}. Dikkatle incele.`;
}

const MODE_DESCRIPTIONS: Record<string, string> = {
  build: 'Okur, yazar ve komut çalıştırır',
  plan: 'Salt okunur analiz; komutlardan önce sorar',
};

export function modeDescription(mode: { id: string; description: string }): string {
  return MODE_DESCRIPTIONS[mode.id] ?? mode.description;
}

export function toolStats(result: ToolResult): string | undefined {
  const meta = result.metadata ?? {};
  if (typeof meta.added === 'number' || typeof meta.removed === 'number') {
    return `+${meta.added ?? 0} −${meta.removed ?? 0}`;
  }
  if (typeof meta.exitCode === 'number') return `çıkış ${meta.exitCode}`;
  if (typeof meta.count === 'number') return `${meta.count} ${meta.count === 1 ? 'eşleşme' : 'eşleşme'}`;
  return undefined;
}

export function formatTokens(count: number): string {
  if (count < 1000) return String(count);
  if (count < 1_000_000) return `${(count / 1000).toFixed(count < 10_000 ? 1 : 0)}k`;
  return `${(count / 1_000_000).toFixed(1)}M`;
}

/** Rough USD cost per 1M tokens [input, output]. Estimates, not quotes. */
const COST_PER_MTOK: Array<{ match: RegExp; cost: [number, number] }> = [
  { match: /claude-opus|opus-4/i, cost: [15, 75] },
  { match: /claude-sonnet|sonnet-4/i, cost: [3, 15] },
  { match: /claude-haiku|haiku/i, cost: [0.25, 1.25] },
  { match: /claude/i, cost: [3, 15] },
  { match: /gpt-5/i, cost: [1.25, 10] },
  { match: /gpt-4\.1/i, cost: [2, 8] },
  { match: /gpt-4o/i, cost: [2.5, 10] },
  { match: /o4-mini|o3|o1/i, cost: [1.1, 4.4] },
  { match: /gemini-2\.5-pro/i, cost: [1.25, 10] },
  { match: /gemini/i, cost: [0.3, 2.5] },
  { match: /^(local|ollama)\//i, cost: [0, 0] },
];

export function estimateCost(modelRef: string, inputTokens: number, outputTokens: number): number {
  const entry = COST_PER_MTOK.find(({ match }) => match.test(modelRef)) ?? { cost: [0, 0] as [number, number] };
  return (inputTokens / 1_000_000) * entry.cost[0] + (outputTokens / 1_000_000) * entry.cost[1];
}

const SPARKS = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/** Tiny ASCII sparkline for per-turn output tokens. */
export function sparkline(values: number[]): string {
  if (values.length === 0) return '';
  const max = Math.max(...values, 1);
  return values.map((value) => SPARKS[Math.min(SPARKS.length - 1, Math.round((value / max) * (SPARKS.length - 1)))]).join('');
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${Math.max(1, Math.round(ms))}ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(1)}s`;
  const minutes = Math.floor(ms / 60_000);
  return `${minutes}m${Math.round((ms % 60_000) / 1000)}s`;
}

export function shortenPath(value: string, max = 48): string {
  if (value.length <= max) return value;
  const parts = value.split('/');
  const tail = parts.slice(-2).join('/');
  if (tail.length + 2 <= max) return `…/${tail}`;
  return `…${value.slice(-(max - 1))}`;
}

export function trimOutput(output: string, maxLines: number): string {
  const lines = output.replace(/\r/g, '').split('\n');
  const cleaned = lines.filter((line, index) => !(line === '' && index === lines.length - 1));
  if (cleaned.length <= maxLines) return cleaned.join('\n');
  const remaining = cleaned.length - maxLines;
  return `${cleaned.slice(0, maxLines).join('\n')}\n… ${remaining} more lines`;
}

export function uid(prefix = 'i'): string {
  return `${prefix}_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 7)}`;
}

export function shortenWorkspace(workspace: string, max = 48): string {
  const home = process.env.HOME;
  const display = home && workspace.startsWith(home) ? `~${workspace.slice(home.length)}` : workspace;
  return shortenPath(display, max);
}

export function relativeTime(iso: string): string {
  const then = new Date(iso).getTime();
  if (Number.isNaN(then)) return '';
  const seconds = Math.max(0, Math.round((Date.now() - then) / 1000));
  if (seconds < 60) return 'az önce';
  if (seconds < 3600) return `${Math.floor(seconds / 60)} dk önce`;
  if (seconds < 86_400) return `${Math.floor(seconds / 3600)} sa önce`;
  if (seconds < 604_800) return `${Math.floor(seconds / 86_400)} gün önce`;
  return new Date(iso).toLocaleDateString('tr-TR');
}
