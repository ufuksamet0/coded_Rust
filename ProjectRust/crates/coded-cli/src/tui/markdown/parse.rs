use regress::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Block {
    Code {
        lang: String,
        lines: Vec<String>,
    },
    Heading {
        level: usize,
        text: String,
    },
    Bullet {
        marker: String,
        depth: usize,
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        task: Option<String>,
    },
    Quote {
        text: String,
    },
    Rule,
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Para {
        lines: Vec<String>,
    },
    Blank,
}
struct Patterns {
    heading: Regex,
    heading_start: Regex,
    bullet: Regex,
    bullet_start: Regex,
    rule: Regex,
    quote: Regex,
    quote_start: Regex,
    delimiter: Regex,
    todo: Regex,
    done: Regex,
    task: Regex,
}
static PATTERNS: LazyLock<Option<Patterns>> = LazyLock::new(|| {
    Some(Patterns {
        heading: Regex::new(r"^(#{1,6})\s+(.*)$").ok()?,
        heading_start: Regex::new(r"^#{1,6}\s").ok()?,
        bullet: Regex::new(r"^(\s*)([-*+]|\d+[.)])\s+(.*)$").ok()?,
        bullet_start: Regex::new(r"^\s*([-*+]|\d+[.)])\s+").ok()?,
        rule: Regex::new(r"^\s*([-*_])\1{2,}\s*$").ok()?,
        quote: Regex::new(r"^>\s?(.*)$").ok()?,
        quote_start: Regex::new(r"^>\s?").ok()?,
        delimiter: Regex::new(r"^:?-+:?$").ok()?,
        todo: Regex::new(r"^\[ \]\s+").ok()?,
        done: Regex::new(r"^\[[xX]\]\s+").ok()?,
        task: Regex::new(r"^\[[ xX]\]\s+").ok()?,
    })
});
pub(super) fn trim(text: &str) -> &str {
    text.trim_matches(super::super::commands::js_whitespace)
}
fn fence(text: &str) -> bool {
    text.trim_start_matches(super::super::commands::js_whitespace)
        .starts_with("```")
}
fn table_row(text: &str) -> bool {
    let text = trim(text);
    text.starts_with('|') && text.ends_with('|') && text[1..].contains('|')
}
fn cells(text: &str) -> Vec<String> {
    let parts: Vec<_> = trim(text).split('|').collect();
    parts[1..parts.len() - 1]
        .iter()
        .map(|s| trim(s).to_owned())
        .collect()
}
fn special(text: &str, p: &Patterns) -> bool {
    fence(text)
        || p.heading_start.find(text).is_some()
        || p.bullet_start.find(text).is_some()
        || p.quote_start.find(text).is_some()
        || p.rule.find(text).is_some()
        || table_row(text)
}
fn group<'a>(text: &'a str, matched: &regress::Match, index: usize) -> &'a str {
    matched
        .group(index)
        .and_then(|range| text.get(range))
        .unwrap_or("")
}

/// The original terminal renderer's Markdown subset, including incomplete fences.
pub fn parse_blocks(input: &str) -> Vec<Block> {
    let input = input.replace("\r\n", "\n");
    let lines: Vec<_> = input.split('\n').collect();
    let Some(p) = PATTERNS.as_ref() else {
        return vec![Block::Para {
            lines: lines.into_iter().map(str::to_owned).collect(),
        }];
    };
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if fence(line) {
            let lang = trim(&trim(line)[3..]).to_owned();
            let mut code = Vec::new();
            i += 1;
            while i < lines.len() && !fence(lines[i]) {
                code.push(lines[i].to_owned());
                i += 1;
            }
            i += 1;
            blocks.push(Block::Code { lang, lines: code });
            continue;
        }
        if trim(line).is_empty() {
            blocks.push(Block::Blank);
            i += 1;
            continue;
        }
        if let Some(m) = p.heading.find(line) {
            blocks.push(Block::Heading {
                level: group(line, &m, 1).len(),
                text: group(line, &m, 2).into(),
            });
            i += 1;
            continue;
        }
        if p.rule.find(line).is_some() {
            blocks.push(Block::Rule);
            i += 1;
            continue;
        }
        if let Some(m) = p.bullet.find(line) {
            let body = group(line, &m, 3);
            let task = if p.todo.find(body).is_some() {
                Some("todo")
            } else if p.done.find(body).is_some() {
                Some("done")
            } else {
                None
            };
            let text = if task.is_some() {
                p.task
                    .find(body)
                    .map(|m| &body[m.range().end..])
                    .unwrap_or(body)
            } else {
                body
            };
            blocks.push(Block::Bullet {
                marker: group(line, &m, 2).into(),
                depth: group(line, &m, 1).encode_utf16().count() / 2,
                text: text.into(),
                task: task.map(str::to_owned),
            });
            i += 1;
            continue;
        }
        if table_row(line)
            && i + 1 < lines.len()
            && table_row(lines[i + 1])
            && cells(lines[i + 1])
                .iter()
                .all(|s| p.delimiter.find(s).is_some())
        {
            let headers = cells(line);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && table_row(lines[i]) {
                rows.push(cells(lines[i]));
                i += 1;
            }
            blocks.push(Block::Table { headers, rows });
            continue;
        }
        if let Some(m) = p.quote.find(line) {
            let mut quote = vec![group(line, &m, 1).to_owned()];
            i += 1;
            while i < lines.len() {
                let Some(prefix) = p.quote_start.find(lines[i]) else {
                    break;
                };
                quote.push(lines[i][prefix.range().end..].to_owned());
                i += 1;
            }
            blocks.push(Block::Quote {
                text: quote.join("\n"),
            });
            continue;
        }
        let mut paragraph = vec![line.to_owned()];
        i += 1;
        while i < lines.len() && !trim(lines[i]).is_empty() && !special(lines[i], p) {
            paragraph.push(lines[i].to_owned());
            i += 1;
        }
        blocks.push(Block::Para { lines: paragraph });
    }
    blocks
}
