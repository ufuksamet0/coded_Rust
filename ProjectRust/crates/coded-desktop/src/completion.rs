use std::ops::Range;

// InputArea.tsx's desktop menu. Other executable commands remain in Help.
const COMMANDS: [(&str, &str); 11] = [
    ("help", "Show help"),
    ("mode", "Switch mode"),
    ("model", "Switch model"),
    ("keys", "Manage API keys"),
    ("clear", "Clear conversation"),
    ("compact", "Compact context"),
    ("init", "Write AGENTS.md"),
    ("sessions", "List sessions"),
    ("resume", "Resume session"),
    ("usage", "Show token usage"),
    ("exit", "Exit"),
];

pub struct Matches {
    pub range: Range<usize>,
    pub choices: Vec<(&'static str, &'static str)>,
}

/// egui carets count Unicode scalars. Convert to UTF-8 boundaries before slicing.
/// The original /\/(\w*)$/ uses ASCII word characters, without the Unicode flag.
pub fn at(text: &str, cursor: usize) -> Option<Matches> {
    let end = text
        .char_indices()
        .nth(cursor)
        .map_or(text.len(), |(i, _)| i);
    let before = &text[..end];
    let slash = before.rfind('/')?;
    let query = &before[slash + 1..];
    if !query
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    let query = query.to_ascii_lowercase();
    let choices = COMMANDS
        .iter()
        .filter(|(name, _)| name.starts_with(&query))
        .copied()
        .collect();
    Some(Matches {
        range: slash..end,
        choices,
    })
}

/// Repair the original partial-token append defect, retaining all surrounding text.
pub fn apply(text: &mut String, range: Range<usize>, command: &str) -> usize {
    let cursor = text[..range.start].chars().count() + command.chars().count() + 2;
    text.replace_range(range, &format!("/{command} "));
    cursor
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;

    #[test]
    fn menu_matches_executed_original_at_unicode_carets() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/evidence/original-desktop-completion.json"
        ))
        .expect("fixture");
        for case in fixture["cases"].as_array().expect("cases") {
            let text = case["text"].as_str().expect("text");
            let cursor = case["cursorChars"].as_u64().expect("cursor") as usize;
            let matched = at(text, cursor);
            let actual: Vec<_> = matched.iter().flat_map(|m| m.choices.iter()).map(|(name, detail)| serde_json::json!({"label":format!("/{name}"),"detail":detail,"insert":format!("/{name} ")})).collect();
            assert_eq!(
                serde_json::json!(actual),
                case["choices"],
                "{text:?} at {cursor}"
            );
            assert_eq!(!actual.is_empty(), case["show"].as_bool().expect("show"));
        }
    }

    #[test]
    fn replacing_partial_token_preserves_unicode_prefix_and_suffix() {
        for (text, cursor, command, expected, caret) in [
            ("/he", 3, "help", "/help ", 6),
            ("😀 /mo suffix", 5, "mode", "😀 /mode  suffix", 8),
            ("prefix / tail", 8, "help", "prefix /help  tail", 13),
            ("İ\n/HE tail", 5, "help", "İ\n/help  tail", 8),
        ] {
            let mut input = text.to_owned();
            let matched = at(&input, cursor).expect("slash token");
            assert_eq!(apply(&mut input, matched.range, command), caret);
            assert_eq!(input, expected);
        }
    }
}
