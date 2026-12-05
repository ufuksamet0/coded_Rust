//! Source-compatible slash-command metadata and ranking.
use std::cmp::Reverse;

#[derive(Debug)]
pub struct SlashCommand {
    pub name: &'static str,
    pub category: &'static str,
    pub args: &'static str,
    pub description: &'static str,
    pub keywords: &'static [&'static str],
}

pub const COMMANDS: &[SlashCommand] = &[
    SlashCommand {
        name: "help",
        category: "Görünüm",
        args: "",
        description: "Komutları ve kısayolları göster",
        keywords: &["yardım", "kısayol", "keys", "shortcut"],
    },
    SlashCommand {
        name: "mode",
        category: "Ajan",
        args: "[build|plan]",
        description: "Ajan modunu değiştir",
        keywords: &["plan", "build", "uygula", "analiz", "salt okunur"],
    },
    SlashCommand {
        name: "model",
        category: "Model",
        args: "[provider/model]",
        description: "Modeli değiştir",
        keywords: &[
            "sağlayıcı",
            "provider",
            "gpt",
            "claude",
            "gemini",
            "deepseek",
            "openrouter",
        ],
    },
    SlashCommand {
        name: "providers",
        category: "Model",
        args: "",
        description: "Sağlayıcıları listele, bağla veya bağlantıyı kes",
        keywords: &[
            "sağlayıcı",
            "saglayici",
            "provider",
            "bağla",
            "bagla",
            "bağlantı",
            "api",
            "anahtar",
            "ollama",
            "yerel",
        ],
    },
    SlashCommand {
        name: "keys",
        category: "Model",
        args: "",
        description: "API anahtarı ekle veya değiştir",
        keywords: &["api", "anahtar", "token", "key", "kimlik"],
    },
    SlashCommand {
        name: "theme",
        category: "Görünüm",
        args: "[dark|light]",
        description: "Renk temasını değiştir",
        keywords: &["tema", "renk", "koyu", "açık", "dark", "light"],
    },
    SlashCommand {
        name: "verbose",
        category: "Görünüm",
        args: "",
        description: "Araç çıktısı ayrıntılarını aç / kapat",
        keywords: &["ayrıntı", "detay", "çıktı", "log"],
    },
    SlashCommand {
        name: "clear",
        category: "Sohbet",
        args: "",
        description: "Sohbeti ve ekranı temizle",
        keywords: &["temizle", "sıfırla", "sil", "reset"],
    },
    SlashCommand {
        name: "compact",
        category: "Sohbet",
        args: "",
        description: "Token boşaltmak için eski bağlamı düşür",
        keywords: &["sıkıştır", "bağlam", "context", "token", "özet"],
    },
    SlashCommand {
        name: "usage",
        category: "Sohbet",
        args: "",
        description: "Bu oturumun token kullanımını göster",
        keywords: &["token", "maliyet", "kullanım", "cost", "sayaç"],
    },
    SlashCommand {
        name: "fork",
        category: "Oturum",
        args: "",
        description: "Sohbeti yeni bir oturuma ayır",
        keywords: &["ayır", "kopya", "dal", "branch"],
    },
    SlashCommand {
        name: "sessions",
        category: "Oturum",
        args: "",
        description: "Kayıtlı oturumlara göz at",
        keywords: &["oturumlar", "geçmiş", "history", "liste"],
    },
    SlashCommand {
        name: "resume",
        category: "Oturum",
        args: "[id]",
        description: "Kayıtlı bir oturuma devam et",
        keywords: &["devam", "sürdür", "yükle", "aç", "load"],
    },
    SlashCommand {
        name: "init",
        category: "Proje",
        args: "",
        description: "Bu proje için AGENTS.md üret",
        keywords: &["agents", "agents.md", "proje", "doküman", "oluştur"],
    },
    SlashCommand {
        name: "exit",
        category: "Sistem",
        args: "",
        description: "Coded'dan çık",
        keywords: &["çık", "kapat", "quit"],
    },
];

pub(crate) fn js_whitespace(c: char) -> bool {
    coded_core::text::js_whitespace(c)
}

pub fn slash_query(input: &str) -> Option<&str> {
    input.strip_prefix('/').filter(|query| !query.contains(' '))
}

pub fn should_run_completion(input: &str) -> bool {
    slash_query(input).is_some_and(|query| !query.trim_matches(js_whitespace).is_empty())
}

// Approximate substring distance over UTF-16 units. With ignoreLocation=true,
// one name field and one-word command names, Fuse ranks errors/query length.
// Dynamic programming avoids JS bit-width dependence. Names are at most nine
// units, so no 32-unit query chunk can meet the original 0.4 threshold.
fn fuzzy_errors(name: &str, query: &[u16]) -> Option<usize> {
    if query.is_empty() || query.len() > 32 {
        return None;
    }
    let mut previous: Vec<usize> = (0..=query.len()).collect();
    let mut best = query.len();
    for unit in name.encode_utf16() {
        let mut row = vec![0; query.len() + 1];
        for (i, expected) in query.iter().enumerate() {
            row[i + 1] = (previous[i] + usize::from(unit != *expected))
                .min(previous[i + 1] + 1)
                .min(row[i] + 1);
        }
        best = best.min(row[query.len()]);
        previous = row;
    }
    (best * 5 <= query.len() * 2).then_some(best)
}

#[derive(Debug, Default)]
pub struct CommandSearch {
    recent: Vec<String>,
}
impl CommandSearch {
    pub fn mark_used(&mut self, name: &str) {
        self.recent.retain(|entry| entry != name);
        self.recent.insert(0, name.into());
        self.recent.truncate(5);
    }

    pub fn filter(&self, query: &str) -> Vec<&'static SlashCommand> {
        let normalized = query.trim_matches(js_whitespace).to_lowercase();
        let query = normalized.strip_prefix('/').unwrap_or(&normalized);
        let units: Vec<_> = query.encode_utf16().collect();
        let mut fuzzy: Vec<_> = COMMANDS
            .iter()
            .enumerate()
            .filter_map(|(i, command)| fuzzy_errors(command.name, &units).map(|errors| (i, errors)))
            .collect();
        fuzzy.sort_by_key(|(_, errors)| *errors);
        let mut ranked = Vec::new();
        for (index, command) in COMMANDS.iter().enumerate() {
            let score = if query.is_empty() {
                1
            } else if command.name == query {
                1000
            } else if command.name.starts_with(query) {
                900 - (command.name.len() - units.len())
            } else if command.keywords.contains(&query) {
                850
            } else if command.name.contains(query) {
                800
            } else if command.keywords.iter().any(|word| word.starts_with(query)) {
                750
            } else if units.len() >= 3 && command.args.contains(query) {
                700
            } else if units.len() >= 3 && command.keywords.iter().any(|word| word.contains(query)) {
                650
            } else if units.len() >= 3 && command.description.to_lowercase().contains(query) {
                600
            } else if let Some(rank) = fuzzy.iter().position(|(i, _)| *i == index) {
                450 - rank * 10
            } else {
                0
            };
            if score > 0 {
                let recent = self
                    .recent
                    .iter()
                    .position(|name| name == command.name)
                    .unwrap_or(99);
                ranked.push((index, score, recent));
            }
        }
        ranked.sort_by_key(|(_, score, recent)| (Reverse(*score), *recent));
        ranked
            .into_iter()
            .map(|(index, _, _)| &COMMANDS[index])
            .collect()
    }
}
