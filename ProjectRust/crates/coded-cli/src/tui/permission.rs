//! Permission prompt interaction, independently testable from terminal IO.
use coded_core::types::{PermissionAnswer, PermissionRequest};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub const WINDOW: usize = 12;
#[derive(Debug, Default)]
pub struct PermissionUi {
    pub offset: usize,
    pub expanded: bool,
    pub typed: String,
    pub diff: super::diff::View,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Review,
    Answer(PermissionAnswer),
}
pub fn dangerous(request: &PermissionRequest) -> bool {
    request
        .warning
        .as_deref()
        .is_some_and(|text| !text.is_empty())
}
pub fn can_preview(request: &PermissionRequest) -> bool {
    request.diff.as_deref().is_some_and(|text| !text.is_empty()) || !request.input.is_empty()
}
pub fn review_body(request: &PermissionRequest) -> String {
    request.diff.clone().unwrap_or_else(|| {
        format!(
            "{}\n\n{}\n",
            request.summary,
            serde_json::to_string_pretty(&request.input).unwrap_or_else(|_| "{}".into())
        )
    })
}
pub fn localize_summary(summary: &str) -> String {
    for (from, to) in [
        ("Run: ", "Çalıştır: "),
        ("Read ", "Oku "),
        ("Write ", "Yaz "),
        ("Edit ", "Düzenle "),
        ("List ", "Listele "),
        ("Find files matching ", "Dosya bul "),
        ("Find ", "Bul "),
        ("Search for ", "Ara "),
    ] {
        if let Some(tail) = summary.strip_prefix(from) {
            return format!("{to}{tail}");
        }
    }
    summary.into()
}
pub fn localize_reason(reason: &str) -> String {
    reason
        .strip_prefix("in ")
        .map(|path| format!("dizin: {path}"))
        .unwrap_or_else(|| reason.into())
}
pub fn localize_warning(warning: &str) -> String {
    let Some(action) = warning
        .strip_prefix("This command ")
        .and_then(|s| s.strip_suffix(". Review it carefully."))
    else {
        return warning.into();
    };
    if action.is_empty() || action.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return warning.into();
    }
    let label = match action {
        "deletes files recursively" => "dosyaları özyinelemeli siler",
        "runs with elevated privileges" => "yükseltilmiş yetkilerle çalışır",
        "formats a filesystem" => "bir dosya sistemini biçimlendirir",
        "writes raw disk data" => "ham disk verisi yazar",
        "rewrites or publishes git history" => "git geçmişini değiştirir veya yayınlar",
        "publishes a package" => "bir paket yayınlar",
        "drops database objects" => "veritabanı nesnelerini siler",
        "contains a fork bomb" => "fork bomb içerir",
        "writes directly to a disk device" => "doğrudan disk aygıtına yazar",
        "restarts the machine" => "makineyi yeniden başlatır",
        _ => action,
    };
    format!("Bu komut {label}. Dikkatle incele.")
}
impl PermissionUi {
    pub fn new(request: &PermissionRequest) -> Self {
        Self {
            diff: super::diff::View::new(request.diff.as_deref().unwrap_or("")),
            ..Self::default()
        }
    }
    pub fn paste(&mut self, text: &str) {
        let printable = text.replace('\r', "");
        if printable.chars().all(|ch| ch >= ' ') {
            self.typed.push_str(&printable);
            // The original input is append-only and capped at 12 UTF-16 units.
            let units: Vec<_> = self.typed.encode_utf16().take(12).collect();
            self.typed = String::from_utf16_lossy(&units);
        }
    }
    pub fn key(&mut self, request: &PermissionRequest, rows: usize, key: KeyEvent) -> Action {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if key.code == KeyCode::Esc || (ctrl && key.code == KeyCode::Char('c')) {
            return Action::Answer(PermissionAnswer::Deny);
        }
        if matches!(key.code, KeyCode::Char('d' | 'D')) {
            self.expanded = !self.expanded;
            return Action::None;
        }
        if ctrl && key.code == KeyCode::Char('e') {
            return if can_preview(request) {
                Action::Review
            } else {
                Action::None
            };
        }
        if dangerous(request) {
            match key.code {
                KeyCode::Enter => {
                    if ["yes", "evet"].contains(&self.typed.trim().to_lowercase().as_str()) {
                        return Action::Answer(PermissionAnswer::Allow);
                    }
                    self.typed.clear();
                }
                KeyCode::Backspace | KeyCode::Delete => {
                    self.typed.pop();
                }
                KeyCode::Char(ch)
                    if !ctrl
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::ALT | KeyModifiers::SUPER) =>
                {
                    self.paste(&ch.to_string());
                    if matches!(ch, 'n' | 'N') {
                        return Action::Answer(PermissionAnswer::Deny);
                    }
                }
                _ => {}
            }
            if matches!(key.code, KeyCode::Char('n' | 'N')) {
                return Action::Answer(PermissionAnswer::Deny);
            }
            return Action::None;
        }
        let max = rows.saturating_sub(WINDOW);
        match key.code {
            KeyCode::Up => self.offset = self.offset.saturating_sub(1),
            KeyCode::Down => self.offset = self.offset.saturating_add(1).min(max),
            KeyCode::PageUp => self.offset = self.offset.saturating_sub(WINDOW),
            KeyCode::PageDown => {
                self.offset = self
                    .offset
                    .saturating_add(WINDOW)
                    .min(max.saturating_add(WINDOW))
            }
            KeyCode::Char('e' | 'E') if can_preview(request) => return Action::Review,
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => {
                return Action::Answer(PermissionAnswer::Allow);
            }
            KeyCode::Char('a' | 'A') => return Action::Answer(PermissionAnswer::Always),
            KeyCode::Char('n' | 'N') => return Action::Answer(PermissionAnswer::Deny),
            _ => {}
        }
        Action::None
    }
}
