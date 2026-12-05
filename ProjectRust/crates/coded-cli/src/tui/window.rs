//! Original item-based transcript selection. Rendering only the selected range
//! avoids formatting all historical Markdown on every frame.
use super::transcript::Item;
use serde::Serialize;
use std::sync::LazyLock;
static ANSI: LazyLock<Option<regress::Regex>> =
    LazyLock::new(|| regress::Regex::new("\u{1b}\\[[0-9;?]*[A-Za-z]").ok());
pub fn wrap_count(text: &str, width: usize) -> usize {
    let columns = width.max(8);
    text.split('\n')
        .map(|line| {
            let mut count = 0;
            let mut last = 0;
            if let Some(pattern) = ANSI.as_ref() {
                for found in pattern.find_iter(line) {
                    count += line[last..found.start()].encode_utf16().count();
                    last = found.end();
                }
            }
            count += line[last..].encode_utf16().count();
            count.div_ceil(columns).max(1)
        })
        .sum()
}
pub fn estimate_height(item: &Item, width: usize) -> usize {
    let usable = width.max(16);
    match item {
        Item::User { text, .. } => 4 + wrap_count(text, usable - 6),
        Item::Assistant { text, .. } => 3 + wrap_count(text, usable - 4),
        Item::Notice(text) => 2 + wrap_count(text, usable - 4),
        Item::Error { text, .. } => 4 + wrap_count(text, usable - 6),
        Item::Tool(tool) => {
            let output = if tool.output.is_empty() {
                0
            } else {
                tool.output.replace('\r', "").split('\n').count()
            };
            let diff = tool
                .diff
                .as_deref()
                .filter(|s| !s.is_empty())
                .map_or(0, |s| s.replace('\r', "").split('\n').count());
            2 + output.min(4) + if diff > 0 { diff.min(10) + 1 } else { 0 }
        }
    }
}
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub start: usize,
    pub end: usize,
    pub hidden_above: usize,
    pub scrolled: bool,
}
pub fn select(
    total: usize,
    height: usize,
    scroll_back: usize,
    mut estimate: impl FnMut(usize) -> usize,
) -> Window {
    let end = total.saturating_sub(scroll_back);
    if end == 0 {
        return Window {
            start: 0,
            end: 0,
            hidden_above: 0,
            scrolled: false,
        };
    }
    let mut used = 0_usize;
    let mut start = end;
    while start > 0 {
        let next = estimate(start - 1);
        if used.saturating_add(next) > height && start < end {
            break;
        }
        used = used.saturating_add(next);
        start -= 1;
    }
    Window {
        start,
        end,
        hidden_above: start,
        scrolled: end < total,
    }
}
/// Index zero is the source banner, whose estimated height is always six.
pub fn items(items: &[Item], width: usize, height: usize, scroll_back: usize) -> Window {
    select(items.len() + 1, height, scroll_back, |i| {
        if i == 0 {
            6
        } else {
            estimate_height(&items[i - 1], width)
        }
    })
}
pub fn estimate_tail(items: &[Item], width: usize, limit: usize) -> usize {
    let mut used = 0_usize;
    for item in items.iter().rev() {
        if used >= limit {
            break;
        }
        used = used.saturating_add(estimate_height(item, width));
    }
    if used < limit {
        used = used.saturating_add(6);
    }
    used
}
