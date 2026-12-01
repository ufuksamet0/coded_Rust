import Fuse from 'fuse.js';

export interface SlashCommand {
  name: string;
  args?: string;
  description: string;
}

export const SLASH_COMMANDS: SlashCommand[] = [
  { name: 'help', description: 'Komutları ve kısayolları göster' },
  { name: 'mode', args: '[build|plan]', description: 'Ajan modunu değiştir' },
  { name: 'model', args: '[provider/model]', description: 'Modeli değiştir' },
  { name: 'theme', args: '[dark|light]', description: 'Renk temasını değiştir' },
  { name: 'verbose', description: 'Araç çıktısı ayrıntılarını aç / kapat' },
  { name: 'keys', description: 'API anahtarı ekle veya değiştir' },
  { name: 'clear', description: 'Sohbeti ve ekranı temizle' },
  { name: 'compact', description: 'Token boşaltmak için eski bağlamı düşür' },
  { name: 'fork', description: 'Sohbeti yeni bir oturuma ayır' },
  { name: 'init', description: 'Bu proje için AGENTS.md üret' },
  { name: 'sessions', description: 'Kayıtlı oturumlara göz at' },
  { name: 'resume', args: '[id]', description: 'Kayıtlı bir oturuma devam et' },
  { name: 'usage', description: 'Bu oturumun token kullanımını göster' },
  { name: 'exit', description: 'Coded\'dan çık' },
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
