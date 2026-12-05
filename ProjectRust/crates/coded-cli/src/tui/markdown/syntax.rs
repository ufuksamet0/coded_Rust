use ratatui::{
    style::{Color, Style},
    text::Span,
};
use std::sync::LazyLock;
use two_face::re_exports::syntect::{
    easy::HighlightLines,
    highlighting::{Color as SyntaxColor, StyleModifier, Theme, ThemeItem},
    parsing::SyntaxSet,
};

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);
fn ansi(index: u8) -> SyntaxColor {
    SyntaxColor {
        r: index,
        g: 0,
        b: 0,
        a: 1,
    }
}
static THEME: LazyLock<Option<Theme>> = LazyLock::new(|| {
    let mut theme = Theme::default();
    theme.settings.foreground = Some(SyntaxColor {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    });
    for (selectors, index) in [
        ("comment, constant.numeric", 2),
        ("string", 1),
        ("keyword, storage, constant.language, entity.name.type", 4),
        (
            "support.function, support.class, support.type, entity.other.attribute-name",
            6,
        ),
        ("meta.function", 3),
        ("entity.name.tag", 4),
        ("punctuation.definition.tag, meta.preprocessor", 8),
        ("meta.mapping.key string", 6),
    ] {
        theme.scopes.push(ThemeItem {
            scope: selectors.parse().ok()?,
            style: StyleModifier {
                foreground: Some(ansi(index)),
                ..Default::default()
            },
        });
    }
    theme.scopes.push(ThemeItem {
        scope: "entity.name.function, variable.parameter".parse().ok()?,
        style: StyleModifier {
            foreground: theme.settings.foreground,
            ..Default::default()
        },
    });
    Some(theme)
});
fn color(color: SyntaxColor) -> Color {
    if color.a == 0 {
        return Color::Reset;
    }
    match color.r {
        1 => Color::Red,
        2 => Color::Green,
        3 => Color::Yellow,
        4 => Color::Blue,
        6 => Color::Cyan,
        8 => Color::DarkGray,
        _ => Color::Reset,
    }
}
fn language(token: &str) -> &str {
    match token {
        "js" => "javascript",
        "ts" => "typescript",
        "sh" | "shell" => "bash",
        "yml" => "yaml",
        "rs" => "rust",
        "py" => "python",
        "csharp" => "C#",
        "fsharp" => "F#",
        "objectivec" => "Objective-C",
        "dos" => "Batch File",
        "x86asm" => "asm",
        _ => token,
    }
}
pub fn supported(token: &str) -> bool {
    let normalized = token.to_ascii_lowercase();
    let token = normalized.as_str();
    matches!(token, "" | "plaintext" | "text" | "txt")
        || SYNTAXES.find_syntax_by_token(language(token)).is_some()
}
/// Preserve code text on unknown languages, disabled colors, parser failure or
/// overly expensive input. Fallback changes styling, never the code content.
pub(super) fn highlight(source: &str, token: &str, no_color: bool) -> Vec<Vec<Span<'static>>> {
    let normalized = token.to_ascii_lowercase();
    let token = normalized.as_str();
    let plain = || {
        source
            .split('\n')
            .map(|line| {
                vec![Span::styled(
                    line.to_owned(),
                    Style::default().fg(Color::Reset),
                )]
            })
            .collect()
    };
    if no_color
        || source.len() > 256 * 1024
        || source.split('\n').any(|line| line.len() > 16 * 1024)
        || matches!(token, "" | "plaintext" | "text" | "txt")
    {
        return plain();
    }
    let Some(syntax) = SYNTAXES.find_syntax_by_token(language(token)) else {
        return plain();
    };
    let Some(theme) = THEME.as_ref() else {
        return plain();
    };
    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut result = Vec::new();
    for line in source.split('\n') {
        let with_ending = format!("{line}\n");
        let Ok(ranges) = highlighter.highlight_line(&with_ending, &SYNTAXES) else {
            return plain();
        };
        let mut spans = Vec::new();
        for (style, text) in ranges {
            let text = text.strip_suffix('\n').unwrap_or(text);
            if !text.is_empty() {
                spans.push(Span::styled(
                    text.to_owned(),
                    Style::default().fg(color(style.foreground)),
                ));
            }
        }
        result.push(spans);
    }
    result
}
