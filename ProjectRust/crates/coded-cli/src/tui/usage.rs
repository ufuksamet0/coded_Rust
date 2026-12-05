//! Source-compatible terminal usage summaries. Prices are the original rough
//! estimates, not live provider quotes or billing records.
use coded_core::types::Usage;

// ECMAScript toFixed rounds the exact binary float, with ties away from zero.
// Formatting Rust floats directly uses ties-to-even, which changes token labels.
pub(crate) fn fixed(value: f64, digits: u32) -> String {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = u128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let scaled = mantissa * 10_u128.pow(digits);
    let shift = exponent - 1023 - 52;
    let rounded = if value == 0.0 {
        0
    } else if shift >= 0 {
        scaled << shift
    } else {
        let shift = (-shift) as u32;
        if shift >= 128 {
            0
        } else {
            let quotient = scaled >> shift;
            let remainder = scaled & ((1_u128 << shift) - 1);
            quotient + u128::from(remainder >= (1_u128 << (shift - 1)))
        }
    };
    if digits == 0 {
        return rounded.to_string();
    }
    let scale = 10_u128.pow(digits);
    format!(
        "{}.{:0width$}",
        rounded / scale,
        rounded % scale,
        width = digits as usize
    )
}
pub fn format_tokens(count: u64) -> String {
    if count < 1000 {
        count.to_string()
    } else if count < 1_000_000 {
        format!(
            "{}k",
            fixed(count as f64 / 1000.0, u32::from(count < 10_000))
        )
    } else {
        format!("{}M", fixed(count as f64 / 1_000_000.0, 1))
    }
}
pub fn estimate_cost(model: &str, usage: Usage) -> f64 {
    let model = model.to_ascii_lowercase();
    let (input, output) = if model.contains("claude-opus") || model.contains("opus-4") {
        (15.0, 75.0)
    } else if model.contains("claude-sonnet") || model.contains("sonnet-4") {
        (3.0, 15.0)
    } else if model.contains("claude-haiku") || model.contains("haiku") {
        (0.25, 1.25)
    } else if model.contains("claude") {
        (3.0, 15.0)
    } else if model.contains("gpt-5") {
        (1.25, 10.0)
    } else if model.contains("gpt-4.1") {
        (2.0, 8.0)
    } else if model.contains("gpt-4o") {
        (2.5, 10.0)
    } else if ["o4-mini", "o3", "o1"].iter().any(|s| model.contains(s)) {
        (1.1, 4.4)
    } else if model.contains("gemini-2.5-pro") {
        (1.25, 10.0)
    } else if model.contains("gemini") {
        (0.3, 2.5)
    } else {
        (0.0, 0.0)
    };
    usage.input_tokens.unwrap_or(0) as f64 / 1_000_000.0 * input
        + usage.output_tokens.unwrap_or(0) as f64 / 1_000_000.0 * output
}
pub fn sparkline(values: &[u64]) -> String {
    const SPARKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max = values.iter().copied().max().unwrap_or(0).max(1) as f64;
    values
        .iter()
        .map(|&value| SPARKS[((value as f64 / max * 7.0).round() as usize).min(7)])
        .collect()
}
pub fn total(usage: Usage) -> u64 {
    usage
        .input_tokens
        .unwrap_or(0)
        .saturating_add(usage.output_tokens.unwrap_or(0))
}
pub fn context_bar(used: u64, budget: u64, width: usize) -> String {
    let ratio = if budget > 0 {
        used as f64 / budget as f64
    } else {
        0.0
    };
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    format!("{}{}", "▰".repeat(filled), "▱".repeat(width - filled))
}
pub fn percentage(used: u64, budget: u64) -> u64 {
    if budget == 0 {
        0
    } else {
        ((used as f64 / budget as f64).min(1.0) * 100.0).round() as u64
    }
}
#[derive(Default)]
pub struct UsageTracker {
    start: Usage,
    output_units: usize,
    rate: u64,
    turns: Vec<Usage>,
}
impl UsageTracker {
    pub fn start(&mut self, usage: Usage) {
        self.start = usage;
        self.output_units = 0;
        self.rate = 0;
    }
    pub fn text(&mut self, delta: &str, elapsed_seconds: f64) {
        self.output_units = self
            .output_units
            .saturating_add(delta.encode_utf16().count());
        self.rate = (self.output_units as f64 / 4.0 / elapsed_seconds.max(0.2)).round() as u64;
    }
    pub fn rate(&self) -> u64 {
        self.rate
    }
    pub fn finish(&mut self, usage: Usage) {
        self.turns.push(Usage {
            input_tokens: Some(
                usage
                    .input_tokens
                    .unwrap_or(0)
                    .saturating_sub(self.start.input_tokens.unwrap_or(0)),
            ),
            output_tokens: Some(
                usage
                    .output_tokens
                    .unwrap_or(0)
                    .saturating_sub(self.start.output_tokens.unwrap_or(0)),
            ),
        });
    }
    pub fn summary(&self, model: &str, usage: Usage) -> String {
        let total = total(usage);
        if total == 0 && self.turns.is_empty() {
            return "Henüz token kullanılmadı.".into();
        }
        let cost = estimate_cost(model, usage);
        let local = model.to_ascii_lowercase();
        let cost_line = if cost > 0.0 {
            format!(
                "~${} estimated cost ({model})",
                fixed(cost, if cost < 0.01 { 4 } else { 2 })
            )
        } else if local.starts_with("local/") || local.starts_with("ollama/") {
            "Local model — no API cost".into()
        } else {
            "Cost estimate unavailable for this model".into()
        };
        let mut result = format!(
            "{} input · {} output · {} total\n{cost_line}",
            format_tokens(usage.input_tokens.unwrap_or(0)),
            format_tokens(usage.output_tokens.unwrap_or(0)),
            format_tokens(total)
        );
        if self.turns.len() > 1 {
            result.push_str(&format!(
                "\nper-turn output {}",
                sparkline(
                    &self
                        .turns
                        .iter()
                        .map(|u| u.output_tokens.unwrap_or(0))
                        .collect::<Vec<_>>()
                )
            ));
        }
        result
    }
}
