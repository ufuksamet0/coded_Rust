//! Original terminal Markdown subset with styled, cell-aware rendering.
mod parse;
pub mod syntax;
use coded_core::config::Theme;
pub use parse::{Block, parse_blocks};
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use regress::Regex;
use std::{collections::VecDeque, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

static INLINE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"(`[^`\n]+`|\*\*[^*\n]+\*\*|__[^_\n]+__|\*[^*\n]+\*|_[^_\n]+_|\[[^\]\n]+\]\([^)\n]+\))",
    )
    .ok()
});
fn rgb(n: u32) -> Color {
    Color::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
#[derive(Clone, Copy)]
struct Colors {
    text: Color,
    muted: Color,
    faint: Color,
    accent: Color,
    soft: Color,
    success: Color,
    border: Color,
    line: Color,
    cyan: Color,
    blue: Color,
}
impl Colors {
    fn new(theme: &Theme) -> Self {
        let values = if *theme == Theme::Light {
            [
                0x1e1b2e, 0x5b5470, 0x8b849e, 0x7c3aed, 0x6d28d9, 0x059669, 0xddd6fe, 0xe4defb,
                0x0e7490, 0x1d4ed8,
            ]
        } else {
            [
                0xece9f7, 0xa79fc4, 0x6f6788, 0xa78bfa, 0xc4b5fd, 0x34d399, 0x3a2f63, 0x2a2347,
                0x67e8f9, 0x8ab4ff,
            ]
        };
        Self {
            text: rgb(values[0]),
            muted: rgb(values[1]),
            faint: rgb(values[2]),
            accent: rgb(values[3]),
            soft: rgb(values[4]),
            success: rgb(values[5]),
            border: rgb(values[6]),
            line: rgb(values[7]),
            cyan: rgb(values[8]),
            blue: rgb(values[9]),
        }
    }
}

pub fn inline(text: &str, theme: &Theme) -> Vec<Span<'static>> {
    let Some(pattern) = INLINE.as_ref() else {
        return vec![Span::raw(text.to_owned())];
    };
    let p = Colors::new(theme);
    let mut result = Vec::new();
    let mut last = 0;
    for matched in pattern.find_iter(text) {
        let range = matched.range();
        if range.start > last {
            result.push(Span::raw(text[last..range.start].to_owned()));
        }
        let token = &text[range.clone()];
        if token.starts_with('`') {
            result.push(Span::styled(
                token[1..token.len() - 1].to_owned(),
                Style::default().fg(p.cyan),
            ));
        } else if token.starts_with("**") || token.starts_with("__") {
            result.push(Span::styled(
                token[2..token.len() - 2].to_owned(),
                Style::default().add_modifier(Modifier::BOLD),
            ));
        } else if token.starts_with('[') {
            if let Some(split) = token.find("](") {
                result.push(Span::styled(
                    token[1..split].to_owned(),
                    Style::default()
                        .fg(p.blue)
                        .add_modifier(Modifier::UNDERLINED),
                ));
                result.push(Span::styled(
                    format!(" ({})", &token[split + 2..token.len() - 1]),
                    Style::default().fg(p.faint),
                ));
            }
        } else {
            result.push(Span::styled(
                token[1..token.len() - 1].to_owned(),
                Style::default().add_modifier(Modifier::ITALIC),
            ));
        }
        last = range.end;
    }
    if last < text.len() {
        result.push(Span::raw(text[last..].to_owned()));
    }
    result
}

#[derive(Clone)]
struct Cell {
    text: String,
    style: Style,
    width: usize,
}
fn cells(spans: Vec<Span<'static>>) -> Vec<Cell> {
    let mut result = Vec::new();
    let mut column = 0;
    for span in spans {
        let normalized: String = span.content.nfc().collect();
        for g in normalized.graphemes(true) {
            if g == "\n" {
                result.push(Cell {
                    text: "\n".into(),
                    style: span.style,
                    width: 0,
                });
                column = 0;
            } else if g == "\t" {
                let count = 8 - column % 8;
                for _ in 0..count {
                    result.push(Cell {
                        text: " ".into(),
                        style: span.style,
                        width: 1,
                    });
                }
                column += count;
            } else {
                let text: String = g.chars().filter(|c| !c.is_control()).collect();
                let width = text.width();
                if !text.is_empty() {
                    result.push(Cell {
                        text,
                        style: span.style,
                        width,
                    });
                    column += width;
                }
            }
        }
    }
    result
}
fn line(cells: Vec<Cell>) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    for cell in cells {
        if let Some(last) = spans.last_mut()
            && last.style == cell.style
        {
            last.content.to_mut().push_str(&cell.text);
        } else {
            spans.push(Span::styled(cell.text, cell.style));
        }
    }
    Line::from(spans)
}

/// Ink's normal wrapping: preserve spaces, wrap words and split oversized words.
pub fn wrap(spans: Vec<Span<'static>>, width: u16) -> Vec<Line<'static>> {
    let width = usize::from(width.max(1));
    let input = cells(spans);
    let mut output = Vec::new();
    for hard_line in input.split(|cell| cell.text == "\n") {
        let mut rows: Vec<Vec<Cell>> = vec![Vec::new()];
        let mut visible = 0;
        let mut start = 0;
        for (word_index, end) in (0..=hard_line.len())
            .filter(|end| *end == hard_line.len() || hard_line[*end].text == " ")
            .enumerate()
        {
            let word = &hard_line[start..end];
            let word_width = word.iter().map(|c| c.width).sum::<usize>();
            if word_index > 0 {
                if visible >= width {
                    rows.push(Vec::new());
                    visible = 0;
                }
                if let Some(row) = rows.last_mut() {
                    row.push(hard_line[start - 1].clone());
                }
                visible += 1;
            }
            if word_width > width {
                let remaining = width.saturating_sub(visible);
                let current_breaks = 1 + (word_width - remaining - 1) / width;
                let next_breaks = (word_width - 1) / width;
                if next_breaks < current_breaks {
                    rows.push(Vec::new());
                    visible = 0;
                }
                for cell in word {
                    if cell.width > 0 && visible > 0 && visible + cell.width > width {
                        rows.push(Vec::new());
                        visible = 0;
                    }
                    if let Some(row) = rows.last_mut() {
                        row.push(cell.clone());
                    }
                    visible += cell.width;
                }
            } else {
                if visible > 0 && word_width > 0 && visible + word_width > width {
                    rows.push(Vec::new());
                    visible = 0;
                }
                if let Some(row) = rows.last_mut() {
                    row.extend_from_slice(word);
                }
                visible += word_width;
            }
            start = end + 1;
        }
        output.extend(rows.into_iter().map(line));
    }
    output
}
fn clip(spans: Vec<Span<'static>>, width: u16) -> Line<'static> {
    let all = cells(spans);
    let total = all.iter().map(|c| c.width).sum::<usize>();
    let width = usize::from(width);
    let truncated = total > width;
    let budget = if truncated {
        width.saturating_sub(1)
    } else {
        width
    };
    let mut result = Vec::new();
    let mut used = 0;
    let mut last = Style::default();
    for cell in all {
        if used + cell.width > budget {
            break;
        }
        used += cell.width;
        last = cell.style;
        result.push(cell);
    }
    if truncated && width > 0 {
        result.push(Cell {
            text: "…".into(),
            style: last,
            width: 1,
        });
    }
    line(result)
}
fn prefixed(
    lines: Vec<Line<'static>>,
    prefix: Vec<Span<'static>>,
    continuation: Vec<Span<'static>>,
) -> Vec<Line<'static>> {
    lines
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let mut spans = if i == 0 {
                prefix.clone()
            } else {
                continuation.clone()
            };
            spans.extend(line.spans);
            Line::from(spans)
        })
        .collect()
}
fn base(spans: Vec<Span<'static>>, style: Style) -> Vec<Span<'static>> {
    spans
        .into_iter()
        .map(|span| Span::styled(span.content, style.patch(span.style)))
        .collect()
}

pub fn render_document(
    input: &str,
    width: u16,
    theme: &Theme,
    no_color: bool,
) -> Vec<Line<'static>> {
    let p = Colors::new(theme);
    let style = |color| Style::default().fg(color);
    let mut result = Vec::new();
    let width = width.max(1);
    for block in parse_blocks(input) {
        match block {
            Block::Blank => result.push(Line::default()),
            Block::Rule => result.extend(wrap(
                vec![Span::styled("─".repeat(36), style(p.faint))],
                width,
            )),
            Block::Heading { level, text } => {
                if level <= 2 {
                    result.push(Line::default());
                }
                result.extend(wrap(
                    vec![Span::styled(
                        text,
                        style(if level == 1 {
                            p.soft
                        } else if level == 2 {
                            p.text
                        } else {
                            p.muted
                        })
                        .add_modifier(Modifier::BOLD),
                    )],
                    width,
                ));
            }
            Block::Para { lines } => result.extend(wrap(
                base(inline(&lines.join("\n"), theme), style(p.text)),
                width,
            )),
            Block::Quote { text } => {
                let prefix = vec![Span::styled("│ ", style(p.faint))];
                result.extend(prefixed(
                    wrap(
                        base(
                            inline(&text, theme),
                            style(p.muted).add_modifier(Modifier::ITALIC),
                        ),
                        width.saturating_sub(2).max(1),
                    ),
                    prefix.clone(),
                    prefix,
                ));
            }
            Block::Bullet {
                marker,
                depth,
                text,
                task,
            } => {
                let marker = match task.as_deref() {
                    Some("done") => "☑",
                    Some("todo") => "☐",
                    _ => {
                        if matches!(marker.as_str(), "-" | "*" | "+") {
                            "•"
                        } else {
                            &marker
                        }
                    }
                };
                let indent = depth
                    .saturating_mul(2)
                    .min(usize::from(width.saturating_sub(3)));
                let prefix = vec![
                    Span::raw(" ".repeat(indent)),
                    Span::styled(
                        format!("{marker} "),
                        style(if task.is_some() { p.success } else { p.accent }),
                    ),
                ];
                let prefix_width = indent + marker.width() + 1;
                let continuation = vec![Span::raw(" ".repeat(prefix_width))];
                result.extend(prefixed(
                    wrap(
                        base(
                            inline(&text, theme),
                            style(if task.as_deref() == Some("done") {
                                p.muted
                            } else {
                                p.text
                            }),
                        ),
                        width.saturating_sub(prefix_width as u16).max(1),
                    ),
                    prefix,
                    continuation,
                ));
            }
            Block::Code { lang, lines } => {
                result.push(Line::default());
                let prefix = vec![Span::styled("│ ", style(p.border))];
                if !lang.is_empty() {
                    result.extend(prefixed(
                        wrap(
                            vec![Span::styled(
                                lang.clone(),
                                style(p.faint).add_modifier(Modifier::DIM),
                            )],
                            width.saturating_sub(2).max(1),
                        ),
                        prefix.clone(),
                        prefix.clone(),
                    ));
                }
                for spans in syntax::highlight(&lines.join("\n"), &lang, no_color) {
                    result.extend(prefixed(
                        vec![clip(spans, width.saturating_sub(2))],
                        prefix.clone(),
                        prefix.clone(),
                    ));
                }
                result.push(Line::default());
            }
            Block::Table { headers, rows } => {
                let widths: Vec<_> = headers
                    .iter()
                    .enumerate()
                    .map(|(i, h)| {
                        rows.iter()
                            .map(|row| row.get(i).map(|s| s.width()).unwrap_or(0))
                            .chain([h.width()])
                            .max()
                            .unwrap_or(0)
                            .min(40)
                    })
                    .collect();
                let border = |left: &str, join: &str, right: &str| {
                    format!(
                        "{left}{}{right}",
                        widths
                            .iter()
                            .map(|width| "─".repeat(width + 2))
                            .collect::<Vec<_>>()
                            .join(join)
                    )
                };
                let row = |values: &[String]| {
                    format!(
                        "│ {} │",
                        widths
                            .iter()
                            .enumerate()
                            .map(|(i, width)| {
                                let content = values.get(i).map(String::as_str).unwrap_or("");
                                let mut text = String::new();
                                let mut used = 0;
                                for g in content.graphemes(true) {
                                    if used + g.width() > *width {
                                        break;
                                    }
                                    text.push_str(g);
                                    used += g.width();
                                }
                                text.push_str(&" ".repeat(width.saturating_sub(used)));
                                text
                            })
                            .collect::<Vec<_>>()
                            .join(" │ ")
                    )
                };
                result.push(Line::default());
                for (text, style) in [
                    (border("┌", "┬", "┐"), style(p.line)),
                    (row(&headers), style(p.soft).add_modifier(Modifier::BOLD)),
                    (border("├", "┼", "┤"), style(p.line)),
                ] {
                    result.extend(wrap(vec![Span::styled(text, style)], width));
                }
                for cells in rows.iter().take(20) {
                    result.extend(wrap(vec![Span::styled(row(cells), style(p.text))], width));
                }
                if rows.len() > 20 {
                    result.extend(wrap(
                        vec![Span::styled(
                            format!("… {} satır daha", rows.len() - 20),
                            style(p.faint),
                        )],
                        width,
                    ));
                }
                result.extend(wrap(
                    vec![Span::styled(border("└", "┴", "┘"), style(p.line))],
                    width,
                ));
                result.push(Line::default());
            }
        }
    }
    result
}

struct Cached {
    text: String,
    width: u16,
    light: bool,
    no_color: bool,
    lines: Vec<Line<'static>>,
    bytes: usize,
}
#[derive(Default)]
pub struct MarkdownCache {
    entries: VecDeque<Cached>,
    bytes: usize,
}
impl MarkdownCache {
    pub fn render(
        &mut self,
        text: &str,
        width: u16,
        theme: &Theme,
        no_color: bool,
    ) -> Vec<Line<'static>> {
        let light = *theme == Theme::Light;
        if let Some(index) = self.entries.iter().position(|entry| {
            entry.text == text
                && entry.width == width
                && entry.light == light
                && entry.no_color == no_color
        }) && let Some(entry) = self.entries.remove(index)
        {
            let lines = entry.lines.clone();
            self.entries.push_back(entry);
            return lines;
        }
        let lines = render_document(text, width, theme, no_color);
        let bytes = text.len()
            + lines.len() * std::mem::size_of::<Line<'static>>()
            + lines
                .iter()
                .map(|line| {
                    line.spans
                        .iter()
                        .map(|s| s.content.len() + std::mem::size_of::<Span<'static>>())
                        .sum::<usize>()
                })
                .sum::<usize>();
        if bytes <= 8 * 1024 * 1024 {
            while self.entries.len() >= 32 || self.bytes + bytes > 8 * 1024 * 1024 {
                if let Some(old) = self.entries.pop_front() {
                    self.bytes -= old.bytes;
                } else {
                    break;
                }
            }
            self.bytes += bytes;
            self.entries.push_back(Cached {
                text: text.into(),
                width,
                light,
                no_color,
                lines: lines.clone(),
                bytes,
            });
        }
        lines
    }
    pub fn retained(&self) -> (usize, usize) {
        (self.entries.len(), self.bytes)
    }
}
