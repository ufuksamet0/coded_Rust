//! Chronological terminal presentation, separate from model context compaction.
use coded_core::types::{ChatMessage, ToolCall, ToolResult};
use serde::Serialize;
use serde_json::Value;
use std::{collections::HashMap, time::Instant};

fn js_string(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| js_string(Some(v)))
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Number(number)) => {
            let value = number.as_f64().unwrap_or(0.0);
            if value == 0.0 {
                return "0".into();
            }
            if value.abs() >= 1e21 || value.abs() < 1e-6 {
                let scientific = format!("{value:e}");
                if let Some((mantissa, exponent)) = scientific.split_once('e')
                    && let Ok(exponent) = exponent.parse::<i32>()
                {
                    return format!(
                        "{mantissa}e{}{exponent}",
                        if exponent >= 0 { "+" } else { "" }
                    );
                }
                scientific
            } else {
                value.to_string()
            }
        }
        Some(value) => value.to_string(),
    }
}
pub fn summarize_call(call: &ToolCall) -> String {
    let input = &call.input;
    let path = input.get("path").and_then(Value::as_str).unwrap_or("");
    match call.name.as_str() {
        "read_file" => format!("Oku {path}"),
        "write_file" => format!("Yaz {path}"),
        "edit_file" => format!("Düzenle {path}"),
        "list_dir" => format!("Listele {}", if path.is_empty() { "." } else { path }),
        "glob" => format!("Bul {}", js_string(input.get("pattern"))),
        "grep" => format!("Ara /{}/", js_string(input.get("pattern"))),
        "run_command" => {
            let command = js_string(input.get("command"));
            let units: Vec<_> = command.encode_utf16().collect();
            format!(
                "$ {}",
                if units.len() > 70 {
                    format!("{}…", String::from_utf16_lossy(&units[..67]))
                } else {
                    command
                }
            )
        }
        _ => call.name.clone(),
    }
}
pub fn tool_stats(result: &ToolResult) -> Option<String> {
    let meta = result.metadata.as_ref()?;
    if meta.get("added").is_some_and(Value::is_number)
        || meta.get("removed").is_some_and(Value::is_number)
    {
        let n = |name| {
            meta.get(name)
                .filter(|v| !v.is_null())
                .map(|v| js_string(Some(v)))
                .unwrap_or_else(|| "0".into())
        };
        Some(format!("+{} −{}", n("added"), n("removed")))
    } else if meta.get("exitCode").is_some_and(Value::is_number) {
        Some(format!("çıkış {}", js_string(meta.get("exitCode"))))
    } else if meta.get("count").is_some_and(Value::is_number) {
        Some(format!("{} eşleşme", js_string(meta.get("count"))))
    } else {
        None
    }
}
pub fn format_duration(ms: f64) -> String {
    if ms < 1000.0 {
        format!("{}ms", ms.round().max(1.0) as u64)
    } else if ms < 60_000.0 {
        format!("{}s", super::usage::fixed(ms / 1000.0, 1))
    } else {
        format!(
            "{}m{}s",
            (ms / 60000.0).floor() as u64,
            ((ms % 60000.0) / 1000.0).round() as u64
        )
    }
}
pub fn format_elapsed(ms: f64) -> String {
    if ms < 1000.0 {
        format!("{}ms", ms.round().max(0.0) as u64)
    } else {
        format!("{}s", super::usage::fixed(ms / 1000.0, 1))
    }
}
pub fn spinner(tick: u64) -> char {
    const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
    FRAMES[((tick as f64 / 80.0).floor() as usize) % FRAMES.len()]
}
pub fn progress(tick: u64) -> usize {
    ((tick as f64 / 120.0) % 20.0).floor() as usize
}
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Clipped {
    pub text: String,
    pub hidden: usize,
}
pub fn clip_lines(text: &str, limit: usize) -> Clipped {
    let normalized = text.replace('\r', "");
    let lines: Vec<_> = normalized.split('\n').collect();
    Clipped {
        text: lines
            .iter()
            .take(limit)
            .copied()
            .collect::<Vec<_>>()
            .join("\n"),
        hidden: lines.len().saturating_sub(limit),
    }
}
pub fn strip_command_header(text: &str) -> String {
    let mut lines: Vec<_> = text.split('\n').collect();
    let mut start = 0;
    if lines.first().is_some_and(|s| s.starts_with("$ ")) {
        start += 1;
    }
    if lines
        .get(start)
        .is_some_and(|s| s.starts_with("exit code:"))
    {
        start += 1;
    }
    while lines.get(start) == Some(&"") {
        start += 1;
    }
    lines.drain(..start.min(lines.len()));
    lines.join("\n")
}
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ToolItem {
    pub name: String,
    pub summary: String,
    pub status: String,
    pub output: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
    #[serde(skip)]
    pub diff_view: super::diff::View,
}
impl ToolItem {
    pub fn new(result: &ToolResult, call: Option<&ToolCall>, at: Option<i64>) -> Self {
        let diff = result
            .metadata
            .as_ref()
            .and_then(|m| m.get("diff"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        Self {
            name: result.name.clone(),
            summary: call
                .map(summarize_call)
                .unwrap_or_else(|| result.name.clone()),
            status: if result.is_error == Some(true) {
                "error"
            } else {
                "done"
            }
            .into(),
            output: result.content.clone(),
            diff_view: super::diff::View::new(diff.as_deref().unwrap_or("")),
            diff,
            stats: tool_stats(result),
            duration_ms: result
                .metadata
                .as_ref()
                .and_then(|m| m.get("durationMs"))
                .and_then(Value::as_f64),
            at,
        }
    }
    pub fn detail(&self, verbose: bool) -> Option<Clipped> {
        if self
            .output
            .trim_matches(super::commands::js_whitespace)
            .is_empty()
        {
            return None;
        }
        let output = if self.status == "error" {
            self.output.clone()
        } else if self.diff.as_deref().is_some_and(|s| !s.is_empty()) {
            return None;
        } else if self.name == "run_command" {
            strip_command_header(&self.output)
        } else {
            self.output.clone()
        };
        if output.is_empty() {
            None
        } else {
            Some(clip_lines(&output, if verbose { 200 } else { 4 }))
        }
    }
}
#[derive(Debug)]
pub enum Item {
    User { text: String, at: Option<i64> },
    Assistant { text: String, at: Option<i64> },
    Tool(ToolItem),
    Notice(String),
    Error { text: String, hint: Option<String> },
}
#[derive(Default)]
pub struct Timeline {
    pub items: Vec<Item>,
    calls: HashMap<String, ToolCall>,
}
impl Timeline {
    pub fn from_messages(messages: &[ChatMessage]) -> Self {
        let mut result = Self::default();
        for message in messages {
            result.message(message.clone(), None);
        }
        result
    }
    pub fn message(&mut self, message: ChatMessage, at: Option<i64>) {
        match message {
            ChatMessage::User { content } => self.items.push(Item::User { text: content, at }),
            ChatMessage::Assistant {
                content,
                tool_calls,
            } => {
                for call in tool_calls.unwrap_or_default() {
                    self.calls.insert(call.id.clone(), call);
                }
                if !content
                    .trim_matches(super::commands::js_whitespace)
                    .is_empty()
                {
                    self.items.push(Item::Assistant { text: content, at });
                }
            }
            ChatMessage::Tool { result } => self.items.push(Item::Tool(ToolItem::new(
                &result,
                self.calls.get(&result.tool_call_id),
                at,
            ))),
        }
    }
    pub fn tool(&mut self, result: &ToolResult, call: &ToolCall, at: i64) {
        self.items
            .push(Item::Tool(ToolItem::new(result, Some(call), Some(at))));
    }
    pub fn notice(&mut self, text: String) {
        self.items.push(Item::Notice(text));
    }
    pub fn error(&mut self, text: String, hint: Option<String>) {
        self.items.push(Item::Error { text, hint });
    }
}
pub struct RunningTool {
    pub summary: String,
    pub started: Instant,
}
pub fn now() -> i64 {
    chrono::Local::now().timestamp_millis()
}
pub fn clock(at: Option<i64>) -> String {
    let date = at
        .filter(|t| *t != 0)
        .and_then(|at| {
            chrono::DateTime::from_timestamp_millis(at).map(|d| d.with_timezone(&chrono::Local))
        })
        .unwrap_or_else(chrono::Local::now);
    date.format("%H:%M").to_string()
}

pub fn render_item(
    item: &Item,
    width: u16,
    colors: [ratatui::style::Color; 7],
    theme: &coded_core::config::Theme,
    no_color: bool,
    verbose: bool,
    cache: &mut super::markdown::MarkdownCache,
) -> Vec<ratatui::text::Line<'static>> {
    use ratatui::{
        style::{Modifier, Style},
        text::{Line, Span},
    };
    let [accent, text, muted, faint, border, success, error] = colors;
    let styled = |text: String, color| Span::styled(text, Style::default().fg(color));
    let wrap =
        |text: &str, width, color| super::markdown::wrap(vec![styled(safe(text), color)], width);
    let mut out = vec![Line::default()];
    match item {
        Item::User { text: body, at } => {
            out.push(Line::from(vec![
                Span::styled(
                    "▣ Sen",
                    Style::default().fg(accent).add_modifier(Modifier::BOLD),
                ),
                styled(format!(" {}", clock(*at)), faint),
            ]));
            out.extend(frame(
                wrap(body, width.saturating_sub(4), text),
                width,
                border,
            ));
        }
        Item::Assistant { text: body, at } => {
            out.push(Line::from(vec![
                Span::styled(
                    "◈ Coded",
                    Style::default().fg(accent).add_modifier(Modifier::BOLD),
                ),
                styled(format!(" {}", clock(*at)), faint),
            ]));
            out.extend(cache.render(body, width, theme, no_color));
        }
        Item::Tool(tool) => {
            let mut header = vec![
                styled(
                    if tool.status == "error" {
                        "✗ "
                    } else {
                        "✓ "
                    }
                    .into(),
                    if tool.status == "error" {
                        error
                    } else {
                        success
                    },
                ),
                styled(safe(&tool.summary), text),
            ];
            if let Some(stats) = &tool.stats {
                header.push(styled(format!(" · {}", safe(stats)), faint));
            }
            if let Some(duration) = tool.duration_ms {
                header.push(styled(format!(" · {}", format_duration(duration)), faint));
            }
            header.push(styled(format!(" {}", clock(tool.at)), faint));
            out.extend(super::markdown::wrap(header, width));
            if tool.diff.as_deref().is_some_and(|s| !s.is_empty()) {
                out.extend(
                    tool.diff_view
                        .render(
                            0,
                            if verbose { 200 } else { 10 },
                            [faint, success, error, muted],
                        )
                        .into_iter()
                        .map(indent),
                );
            }
            if let Some(detail) = tool.detail(verbose) {
                out.extend(
                    wrap(
                        &detail.text,
                        width.saturating_sub(2),
                        if tool.status == "error" { error } else { muted },
                    )
                    .into_iter()
                    .map(indent),
                );
                if detail.hidden > 0 {
                    out.extend(
                        wrap(
                            &format!("… {} satır daha · alt+d", detail.hidden),
                            width.saturating_sub(2),
                            faint,
                        )
                        .into_iter()
                        .map(indent),
                    );
                }
            }
        }
        Item::Notice(body) => out.extend(
            wrap(&format!("ℹ {body}"), width.saturating_sub(1), muted)
                .into_iter()
                .map(|mut line| {
                    line.spans.insert(0, Span::raw(" "));
                    line
                }),
        ),
        Item::Error { text: body, hint } => {
            let mut content = vec![Line::styled(
                "Hata",
                Style::default().fg(error).add_modifier(Modifier::BOLD),
            )];
            content.extend(wrap(body, width.saturating_sub(4), text));
            if let Some(hint) = hint {
                content.extend(wrap(hint, width.saturating_sub(4), muted));
            }
            out.extend(frame(content, width, error));
        }
    }
    out
}
fn indent(mut line: ratatui::text::Line<'static>) -> ratatui::text::Line<'static> {
    line.spans.insert(0, ratatui::text::Span::raw("  "));
    line
}
fn safe(text: &str) -> String {
    text.chars()
        .filter(|ch| !ch.is_control() || matches!(*ch, '\n' | '\t'))
        .collect()
}
fn frame(
    content: Vec<ratatui::text::Line<'static>>,
    width: u16,
    color: ratatui::style::Color,
) -> Vec<ratatui::text::Line<'static>> {
    use ratatui::{
        style::Style,
        text::{Line, Span},
    };
    if width < 4 {
        return content;
    }
    let style = Style::default().fg(color);
    let mut out = vec![Line::styled(
        format!("╭{}╮", "─".repeat(usize::from(width - 2))),
        style,
    )];
    for line in content {
        let padding = usize::from(width - 4).saturating_sub(line.width());
        let mut spans = vec![Span::styled("│ ", style)];
        spans.extend(line.spans);
        spans.push(Span::styled(format!("{} │", " ".repeat(padding)), style));
        out.push(Line::from(spans));
    }
    out.push(Line::styled(
        format!("╰{}╯", "─".repeat(usize::from(width - 2))),
        style,
    ));
    out
}
pub fn render_running(
    summary: &str,
    elapsed: f64,
    tick: u64,
    width: u16,
    colors: [ratatui::style::Color; 4],
) -> Vec<ratatui::text::Line<'static>> {
    use ratatui::{
        style::Style,
        text::{Line, Span},
    };
    use unicode_width::UnicodeWidthStr;
    let [accent, text, faint, border] = colors;
    let elapsed = format_elapsed(elapsed);
    let inside = width.saturating_sub(4);
    let label = super::palette::clipped(
        &format!("{} {}", spinner(tick), summary),
        inside.saturating_sub(elapsed.len() as u16 + 1),
    );
    let padding = usize::from(inside).saturating_sub(label.width() + elapsed.len());
    let header = Line::from(vec![
        Span::styled(label, Style::default().fg(text)),
        Span::styled(
            format!("{}{elapsed}", " ".repeat(padding)),
            Style::default().fg(faint),
        ),
    ]);
    let filled = progress(tick);
    let bar = Line::from(vec![
        Span::styled("▰".repeat(filled), Style::default().fg(accent)),
        Span::styled("▱".repeat(20 - filled), Style::default().fg(border)),
    ]);
    let bar = super::markdown::wrap(bar.spans, inside);
    let mut content = vec![header];
    content.extend(bar);
    let mut out = vec![Line::default()];
    out.extend(frame(content, width, border));
    out
}
