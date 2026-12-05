import Fuse from 'fuse.js';

export type CommandCategory =
  | 'Model'
  | 'Ajan'
  | 'Sohbet'
  | 'Oturum'
  | 'Proje'
  | 'Görünüm'
  | 'Sistem';

export interface SlashCommand {
  name: string;
  args?: string;
  description: string;
  category: CommandCategory;
  /** Extra search terms so Turkish synonyms and English ids both match. */
  keywords?: string[];
}

export const SLASH_COMMANDS: SlashCommand[] = [
  {
    name: 'help',
    description: 'Komutları ve kısayolları göster',
    category: 'Görünüm',
    keywords: ['yardım', 'kısayol', 'keys', 'shortcut'],
  },
  {
    name: 'mode',
    args: '[build|plan]',
    description: 'Ajan modunu değiştir',
    category: 'Ajan',
    keywords: ['plan', 'build', 'uygula', 'analiz', 'salt okunur'],
  },
  {
    name: 'model',
    args: '[provider/model]',
    description: 'Modeli değiştir',
    category: 'Model',
    keywords: ['sağlayıcı', 'provider', 'gpt', 'claude', 'gemini', 'deepseek', 'openrouter'],
  },
  {
    name: 'providers',
    description: 'Sağlayıcıları listele, bağla veya bağlantıyı kes',
    category: 'Model',
    keywords: [
      'sağlayıcı',
      'saglayici',
      'provider',
      'bağla',
      'bagla',
      'bağlantı',
      'api',
      'anahtar',
      'ollama',
      'yerel',
    ],
  },
  {
    name: 'keys',
    description: 'API anahtarı ekle veya değiştir',
    category: 'Model',
    keywords: ['api', 'anahtar', 'token', 'key', 'kimlik'],
  },
  {
    name: 'theme',
    args: '[dark|light]',
    description: 'Renk temasını değiştir',
    category: 'Görünüm',
    keywords: ['tema', 'renk', 'koyu', 'açık', 'dark', 'light'],
  },
  {
    name: 'verbose',
    description: 'Araç çıktısı ayrıntılarını aç / kapat',
    category: 'Görünüm',
    keywords: ['ayrıntı', 'detay', 'çıktı', 'log'],
  },
  {
    name: 'clear',
    description: 'Sohbeti ve ekranı temizle',
    category: 'Sohbet',
    keywords: ['temizle', 'sıfırla', 'sil', 'reset'],
  },
  {
    name: 'compact',
    description: 'Token boşaltmak için eski bağlamı düşür',
    category: 'Sohbet',
    keywords: ['sıkıştır', 'bağlam', 'context', 'token', 'özet'],
  },
  {
    name: 'usage',
    description: 'Bu oturumun token kullanımını göster',
    category: 'Sohbet',
    keywords: ['token', 'maliyet', 'kullanım', 'cost', 'sayaç'],
  },
  {
    name: 'fork',
    description: 'Sohbeti yeni bir oturuma ayır',
    category: 'Oturum',
    keywords: ['ayır', 'kopya', 'dal', 'branch'],
  },
  {
    name: 'sessions',
    description: 'Kayıtlı oturumlara göz at',
    category: 'Oturum',
    keywords: ['oturumlar', 'geçmiş', 'history', 'liste'],
  },
  {
    name: 'resume',
    args: '[id]',
    description: 'Kayıtlı bir oturuma devam et',
    category: 'Oturum',
    keywords: ['devam', 'sürdür', 'yükle', 'aç', 'load'],
  },
  {
    name: 'init',
    description: 'Bu proje için AGENTS.md üret',
    category: 'Proje',
    keywords: ['agents', 'agents.md', 'proje', 'doküman', 'oluştur'],
  },
  {
    name: 'exit',
    description: "Coded'dan çık",
    category: 'Sistem',
    keywords: ['çık', 'kapat', 'quit'],
  },
];

const fuse = new Fuse(SLASH_COMMANDS, {
  keys: ['name'],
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

/**
 * Score a command against the typed query. Name matches always outrank
 * description or keyword matches, so `/mod` lists `/mode` and `/model` before
 * anything that merely mentions models.
 */
function scoreCommand(command: SlashCommand, query: string, fuseIndex: number | undefined): number {
  const name = command.name.toLowerCase();
  const keywords = (command.keywords ?? []).map((keyword) => keyword.toLowerCase());
  const args = (command.args ?? '').toLowerCase();
  const description = command.description.toLowerCase();
  const longEnough = query.length >= 3;

  if (name === query) return 1000;
  if (name.startsWith(query)) return 900 - (name.length - query.length);
  if (keywords.some((keyword) => keyword === query)) return 850;
  if (name.includes(query)) return 800;
  if (keywords.some((keyword) => keyword.startsWith(query))) return 750;
  if (longEnough && args.includes(query)) return 700;
  if (longEnough && keywords.some((keyword) => keyword.includes(query))) return 650;
  if (longEnough && description.includes(query)) return 600;
  if (fuseIndex !== undefined) return 450 - fuseIndex * 10;
  return 0;
}

export function filterCommands(query: string): SlashCommand[] {
  const normalized = query.trim().toLowerCase().replace(/^\//, '');
  if (!normalized) {
    const rank = new Map(recent.map((name, index) => [name, index]));
    return [...SLASH_COMMANDS].sort(
      (a, b) => (rank.get(a.name) ?? 99) - (rank.get(b.name) ?? 99),
    );
  }

  const fuzzy = new Map(
    fuse.search(normalized).map((hit, index) => [hit.item.name, index] as const),
  );
  const rank = new Map(recent.map((name, index) => [name, index]));

  return SLASH_COMMANDS.map((command) => ({
    command,
    score: scoreCommand(command, normalized, fuzzy.get(command.name)),
    recent: rank.get(command.name) ?? 99,
  }))
    .filter((entry) => entry.score > 0)
    .sort((a, b) => b.score - a.score || a.recent - b.recent)
    .map((entry) => entry.command);
}
