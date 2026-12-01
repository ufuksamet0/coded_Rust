import Fuse from 'fuse.js';

export interface SlashCommand {
  name: string;
  args?: string;
  description: string;
}

export const SLASH_COMMANDS: SlashCommand[] = [
  { name: 'help', description: 'Show commands and keyboard shortcuts' },
  { name: 'mode', args: '[build|plan]', description: 'Switch agent mode' },
  { name: 'model', args: '[provider/model]', description: 'Switch model' },
  { name: 'theme', args: '[dark|light]', description: 'Switch color theme' },
  { name: 'verbose', description: 'Expand or collapse tool output details' },
  { name: 'keys', description: 'Add or replace an API key' },
  { name: 'clear', description: 'Clear the conversation and screen' },
  { name: 'compact', description: 'Drop old context to free tokens' },
  { name: 'fork', description: 'Fork this conversation into a new session' },
  { name: 'init', description: 'Generate an AGENTS.md for this project' },
  { name: 'sessions', description: 'Browse saved sessions' },
  { name: 'resume', args: '[id]', description: 'Resume a saved session' },
  { name: 'usage', description: 'Show token usage for this session' },
  { name: 'exit', description: 'Quit Coded' },
];

const fuse = new Fuse(SLASH_COMMANDS, {
  keys: ['name', 'description'],
  threshold: 0.4,
  ignoreLocation: true,
});

/** Recently used commands rank first; updated by markUsed(). */
const recent: string[] = [];

export function markUsed(name: string): void {
  const index = recent.indexOf(name);
  if (index !== -1) recent.splice(index, 1);
  recent.unshift(name);
  if (recent.length > 5) recent.length = 5;
}

export function filterCommands(query: string): SlashCommand[] {
  const normalized = query.toLowerCase();
  let results: SlashCommand[];
  if (!normalized) {
    results = [...SLASH_COMMANDS];
  } else {
    const exact = SLASH_COMMANDS.filter(
      (command) =>
        command.name.startsWith(normalized) || command.description.toLowerCase().includes(normalized),
    );
    const fuzzy = fuse.search(normalized).map((hit) => hit.item);
    const seen = new Set(exact.map((command) => command.name));
    results = [...exact, ...fuzzy.filter((command) => !seen.has(command.name))];
  }
  // Most recently used first (stable for the rest).
  const rank = new Map(recent.map((name, index) => [name, index]));
  return results
    .map((command, index) => ({ command, index }))
    .sort((a, b) => (rank.get(a.command.name) ?? 999) - (rank.get(b.command.name) ?? 999) || a.index - b.index)
    .map(({ command }) => command)
    .slice(0, 8);
}
