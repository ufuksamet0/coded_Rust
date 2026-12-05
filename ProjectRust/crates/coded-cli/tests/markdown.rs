#![allow(clippy::expect_used)]
use coded_cli::tui::markdown::{self, MarkdownCache};
use coded_core::config::Theme;
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use serde_json::{Value, json};
fn fixture() -> Value {
    serde_json::from_str(include_str!("markdown-fixtures.json")).expect("oracle")
}
fn color(c: Option<Color>) -> Value {
    match c {
        Some(Color::Rgb(r, g, b)) => json!(format!("#{r:02x}{g:02x}{b:02x}")),
        None => Value::Null,
        _ => json!(format!("{c:?}")),
    }
}
fn text(lines: &[Line<'_>]) -> Vec<String> {
    lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
        })
        .collect()
}
#[test]
fn blocks_and_inline_styles_match_executed_original_functions() {
    let fixture = fixture();
    for case in fixture["blocks"].as_array().expect("blocks") {
        assert_eq!(
            json!(markdown::parse_blocks(
                case["input"].as_str().expect("input")
            )),
            case["output"],
            "{}",
            case["input"]
        );
    }
    for case in fixture["inlines"].as_array().expect("inlines") {
        let theme = if case["theme"] == "light" {
            Theme::Light
        } else {
            Theme::Dark
        };
        let actual:Vec<_>=markdown::inline(case["input"].as_str().expect("input"),&theme).iter().map(|span|json!({"text":span.content,"color":color(span.style.fg),"bold":span.style.add_modifier.contains(Modifier::BOLD),"italic":span.style.add_modifier.contains(Modifier::ITALIC),"underline":span.style.add_modifier.contains(Modifier::UNDERLINED)})).collect();
        let mut normalized: Vec<Value> = Vec::new();
        for span in actual {
            if let Some(last) = normalized.last_mut()
                && ["color", "bold", "italic", "underline"]
                    .iter()
                    .all(|key| last[key] == span[key])
            {
                last["text"] = json!(format!(
                    "{}{}",
                    last["text"].as_str().expect("text"),
                    span["text"].as_str().expect("text")
                ));
            } else {
                normalized.push(span);
            }
        }
        assert_eq!(json!(normalized), case["output"], "{}", case["input"]);
    }
}
#[test]
fn styled_wrapping_matches_original_ink_unicode_tabs_and_spaces() {
    for case in fixture()["wrapping"].as_array().expect("wraps") {
        let actual = markdown::wrap(
            vec![Span::styled(
                case["input"].as_str().expect("input").to_owned(),
                Style::default().add_modifier(Modifier::BOLD),
            )],
            case["width"].as_u64().expect("width") as u16,
        );
        assert_eq!(
            json!(text(&actual)),
            case["output"],
            "input={} width={}",
            case["input"],
            case["width"]
        );
        assert!(
            actual
                .iter()
                .flat_map(|line| &line.spans)
                .all(|span| span.style.add_modifier.contains(Modifier::BOLD))
        );
    }
}
#[test]
fn actual_render_has_structure_highlighting_and_text_preserving_fallbacks() {
    let source = "# Heading\n- [ ] todo\n- [x] done\n> quoted **bold**\n\n| Key | Value |\n|--|--|\n| a | b |\n\n```rust\nfn main() { let x = 42; }\n```";
    let rendered = markdown::render_document(source, 80, &Theme::Dark, false);
    let visible = text(&rendered).join("\n");
    for expected in [
        "Heading",
        "☐ todo",
        "☑ done",
        "│ quoted bold",
        "┌",
        "│ Key",
        "│ a",
        "fn main()",
    ] {
        assert!(visible.contains(expected), "{expected}: {visible}");
    }
    assert!(!visible.contains("```"));
    assert!(
        rendered
            .iter()
            .flat_map(|line| &line.spans)
            .any(|s| s.style.fg == Some(Color::Blue))
    );
    assert!(
        rendered
            .iter()
            .flat_map(|line| &line.spans)
            .any(|s| s.style.fg == Some(Color::Green))
    );
    for lang in [
        "rust",
        "RUST",
        "typescript",
        "TS",
        "toml",
        "python",
        "json",
        "csharp",
        "objectivec",
    ] {
        assert!(markdown::syntax::supported(lang), "{lang}");
    }
    let fallback = markdown::render_document(
        "```unknown\nraw <tag> **text**\n```",
        80,
        &Theme::Light,
        false,
    );
    assert!(text(&fallback).join("\n").contains("raw <tag> **text**"));
    let plain = markdown::render_document("```rust\nfn main() {}\n```", 80, &Theme::Dark, true);
    assert!(
        !plain
            .iter()
            .flat_map(|l| &l.spans)
            .any(|s| matches!(s.style.fg, Some(Color::Blue | Color::Green | Color::Red)))
    );
    let table = format!(
        "| A |\n|--|\n{}",
        (0..23).map(|i| format!("| row{i} |\n")).collect::<String>()
    );
    let table = text(&markdown::render_document(&table, 80, &Theme::Dark, false)).join("\n");
    assert!(
        table.contains("row19") && !table.contains("row20") && table.contains("… 3 satır daha")
    );
}
#[test]
fn cache_is_bounded_and_keys_include_width_theme_and_color_policy() {
    let mut cache = MarkdownCache::default();
    let input = "**bold** a long paragraph of words\n```rust\nfn main() {}\n```";
    let wide = cache.render(input, 80, &Theme::Dark, false);
    assert_eq!(wide, cache.render(input, 80, &Theme::Dark, false));
    assert_ne!(
        text(&wide),
        text(&cache.render(input, 8, &Theme::Dark, false))
    );
    assert_ne!(wide, cache.render(input, 80, &Theme::Light, false));
    assert_ne!(wide, cache.render(input, 80, &Theme::Dark, true));
    for i in 0..50 {
        cache.render(&format!("message {i}"), 40, &Theme::Dark, false);
    }
    let (entries, bytes) = cache.retained();
    assert!(entries <= 32 && bytes <= 8 * 1024 * 1024);
    let count = 8 * 1024 * 1024 / std::mem::size_of::<Line<'static>>() + 10;
    let before = cache.retained();
    let oversized = cache.render(&"\n".repeat(count), 40, &Theme::Dark, false);
    assert_eq!(oversized.len(), count + 1);
    assert_eq!(
        cache.retained(),
        before,
        "Oversized rendered structures must not enter the cache"
    );
    let safe = text(&markdown::render_document(
        "text \u{1b}[31m\u{7} stays",
        20,
        &Theme::Dark,
        false,
    ))
    .join("\n");
    assert!(!safe.contains(['\u{1b}', '\u{7}']));
}
