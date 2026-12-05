/// ECMAScript WhiteSpace/LineTerminator characters used by String.trim().
pub fn js_whitespace(c: char) -> bool {
    matches!(c, '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{00a0}' | '\u{1680}' |
        '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' |
        '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub fn js_trim(text: &str) -> &str {
    text.trim_matches(js_whitespace)
}

pub fn estimate_tokens(text: &str) -> usize {
    text.encode_utf16().count().div_ceil(4)
}

pub fn utf16_slice(text: &str, start: usize, len: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().skip(start).take(len).collect();
    String::from_utf16_lossy(&units)
}
fn grouped(value: usize) -> String {
    let text = value.to_string();
    let mut out = String::new();
    for (i, c) in text.chars().enumerate() {
        if i > 0 && (text.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
pub fn truncate(text: &str, max: usize, note: &str) -> String {
    let count = text.encode_utf16().count();
    if count <= max {
        return text.into();
    }
    format!(
        "{}\n\n… {note}: {} characters omitted",
        utf16_slice(text, 0, max),
        grouped(count - max)
    )
}
pub fn truncate_middle(text: &str, max: usize, note: &str) -> String {
    let count = text.encode_utf16().count();
    if count <= max {
        return text.into();
    }
    let half = max / 2;
    format!(
        "{}\n\n… {note}: {} characters omitted …\n\n{}",
        utf16_slice(text, 0, half),
        grouped(count - max),
        utf16_slice(text, count - half, half)
    )
}
pub fn is_probably_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(8000)];
    sample.contains(&0)
        || (!sample.is_empty()
            && sample
                .iter()
                .filter(|b| **b < 7 || (**b > 14 && **b < 32))
                .count()
                * 10
                > sample.len() * 3)
}
pub fn with_line_numbers(text: &str, start: usize) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let width = (start + lines.len() - 1).to_string().len();
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| format!("{:>width$}\t{line}", start + i))
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn format_duration(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 10_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else if ms < 60_000 {
        format!("{:.0}s", ms as f64 / 1000.0)
    } else {
        format!(
            "{}m {}s",
            ms / 60_000,
            ((ms % 60_000) as f64 / 1000.0).round()
        )
    }
}
