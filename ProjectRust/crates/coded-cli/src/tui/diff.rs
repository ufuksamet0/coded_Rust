//! Original unified-diff rows and paired word emphasis.
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use serde::Serialize;
use std::sync::LazyLock;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    #[serde(rename = "type")]
    pub kind: char,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_line: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_line: Option<u64>,
}
static HUNK: LazyLock<Option<regress::Regex>> =
    LazyLock::new(|| regress::Regex::new(r"^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@").ok());
pub fn parse(diff: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    let (mut old, mut new) = (0_u64, 0_u64);
    for line in diff.replace('\r', "").split('\n') {
        if line.starts_with("--- ") || line.starts_with("+++ ") || line.starts_with("\\ No newline")
        {
            continue;
        }
        if let Some(matched) = HUNK.as_ref().and_then(|pattern| pattern.find(line)) {
            old = matched
                .group(1)
                .and_then(|range| line[range].parse().ok())
                .unwrap_or(0);
            new = matched
                .group(2)
                .and_then(|range| line[range].parse().ok())
                .unwrap_or(0);
            rows.push(Row {
                kind: '@',
                text: line.into(),
                old_line: None,
                new_line: None,
            });
            continue;
        }
        let Some(first) = line.chars().next() else {
            continue;
        };
        let (kind, text, old_line, new_line) = match first {
            '+' => {
                let n = new;
                new = new.saturating_add(1);
                ('+', &line[1..], None, Some(n))
            }
            '-' => {
                let n = old;
                old = old.saturating_add(1);
                ('-', &line[1..], Some(n), None)
            }
            ' ' => {
                let (o, n) = (old, new);
                old = old.saturating_add(1);
                new = new.saturating_add(1);
                (' ', &line[1..], Some(o), Some(n))
            }
            _ => (' ', line, None, None),
        };
        rows.push(Row {
            kind,
            text: text.into(),
            old_line,
            new_line,
        });
    }
    rows
}
#[derive(Debug, Clone, Serialize)]
pub struct Paired {
    pub row: Row,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old: Option<String>,
}
pub fn changed_middle(text: &str, other: &str) -> Option<String> {
    let a: Vec<_> = text.encode_utf16().collect();
    let b: Vec<_> = other.encode_utf16().collect();
    let prefix = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let middle = &a[prefix..a.len() - suffix];
    if (prefix == 0 && suffix == 0) || middle.is_empty() || middle.len() == a.len() {
        None
    } else {
        Some(String::from_utf16_lossy(middle))
    }
}
pub fn pair(rows: &[Row]) -> Vec<Paired> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        if rows[i].kind != '-' {
            out.push(Paired {
                row: rows[i].clone(),
                old: None,
            });
            i += 1;
            continue;
        }
        let start = i;
        while i < rows.len() && rows[i].kind == '-' {
            i += 1;
        }
        let added = i;
        while i < rows.len() && rows[i].kind == '+' {
            i += 1;
        }
        let paired = (added - start).min(i - added);
        for k in 0..paired {
            let (r, a) = (&rows[start + k], &rows[added + k]);
            out.push(Paired {
                row: r.clone(),
                old: changed_middle(&r.text, &a.text),
            });
            out.push(Paired {
                row: a.clone(),
                old: changed_middle(&a.text, &r.text),
            });
        }
        for row in rows[start + paired..added]
            .iter()
            .chain(&rows[added + paired..i])
        {
            out.push(Paired {
                row: row.clone(),
                old: None,
            });
        }
    }
    out
}
pub fn render(diff: &str, offset: usize, limit: usize, colors: [Color; 4]) -> Vec<Line<'static>> {
    View::new(diff).render(offset, limit, colors)
}
#[derive(Debug, Default, Clone)]
pub struct View {
    rows: Vec<Row>,
    paired: Vec<Paired>,
}
impl View {
    pub fn new(diff: &str) -> Self {
        let rows = parse(diff);
        let paired = pair(&rows);
        Self { rows, paired }
    }
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
    pub fn render(&self, offset: usize, limit: usize, colors: [Color; 4]) -> Vec<Line<'static>> {
        let rows = &self.rows;
        let paired = &self.paired;
        let mut lines = Vec::new();
        let width = rows
            .iter()
            .flat_map(|row| [row.old_line.unwrap_or(0), row.new_line.unwrap_or(0)])
            .max()
            .unwrap_or(1)
            .to_string()
            .len()
            .max(3);
        if offset > 0 {
            lines.push(Line::styled(
                format!("↑ {offset} satır daha"),
                Style::default().fg(colors[0]),
            ));
        }
        for entry in paired.iter().skip(offset).take(limit) {
            let row = &entry.row;
            if row.kind == '@' {
                lines.push(Line::styled(
                    safe(&row.text),
                    Style::default().fg(colors[0]),
                ));
                continue;
            }
            let label = |n: Option<u64>| {
                if let Some(n) = n.filter(|n| *n > 0) {
                    format!("{n:>width$}")
                } else {
                    " ".repeat(width)
                }
            };
            let color = match row.kind {
                '+' => colors[1],
                '-' => colors[2],
                _ => colors[3],
            };
            let mut spans = vec![
                Span::styled(
                    format!("{} {} ", label(row.old_line), label(row.new_line)),
                    Style::default().fg(colors[0]),
                ),
                Span::styled(row.kind.to_string(), Style::default().fg(color)),
            ];
            if let Some((start, middle)) = entry
                .old
                .as_ref()
                .and_then(|middle| row.text.find(middle).map(|start| (start, middle)))
            {
                spans.push(Span::styled(
                    safe(&row.text[..start]),
                    Style::default().fg(color),
                ));
                spans.push(Span::styled(
                    safe(middle),
                    Style::default().fg(color).add_modifier(Modifier::REVERSED),
                ));
                spans.push(Span::styled(
                    safe(&row.text[start + middle.len()..]),
                    Style::default().fg(color),
                ));
            } else {
                spans.push(Span::styled(safe(&row.text), Style::default().fg(color)));
            }
            lines.push(Line::from(spans));
        }
        let hidden = paired.len().saturating_sub(offset.saturating_add(limit));
        if hidden > 0 {
            lines.push(Line::styled(
                format!("[+] {hidden} satır daha"),
                Style::default().fg(colors[0]),
            ));
        }
        lines
    }
}
fn safe(text: &str) -> String {
    text.chars()
        .filter(|ch| !ch.is_control() || *ch == '\t')
        .collect::<String>()
        .replace('\t', "    ")
}
