//! fast-glob's pattern-list rules around the Rust picomatch compiler.
use crate::{CodedError, Result};
use std::borrow::Cow;

const MAX_PATTERN_UNITS: usize = 65_536;
const MAX_NESTING: usize = 128;
const MAX_RANGE: u128 = 1000;

pub(crate) fn normalize_slashes(pattern: &str) -> String {
    let mut output = String::with_capacity(pattern.len());
    let mut previous_slash = false;
    for (index, c) in pattern.chars().enumerate() {
        if c == '/' && previous_slash && index != 1 {
            continue;
        }
        previous_slash = c == '/';
        output.push(c);
    }
    output
}

pub(crate) struct Matcher(Vec<picomatch_rs::Matcher>);
impl Matcher {
    pub(crate) fn is_match(&self, candidate: &str) -> Result<bool> {
        let encoded = code_units(candidate);
        for matcher in &self.0 {
            if matcher
                .is_match(&encoded)
                .map_err(|error| CodedError::tool(format!("Glob match failed: {error:?}")))?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

// JavaScript's non-Unicode RegExp consumes UTF-16 code units. Encode each
// surrogate as a distinct supplementary private-use scalar for the Unicode
// Rust regex engine. Actual supplementary PUA input is encoded too, so it
// cannot collide with a surrogate marker. BMP characters remain unchanged.
fn code_units(value: &str) -> Cow<'_, str> {
    if value.chars().all(|c| (c as u32) <= 0xffff) {
        return Cow::Borrowed(value);
    }
    Cow::Owned(
        value
            .encode_utf16()
            .filter_map(|unit| {
                char::from_u32(if (0xd800..=0xdfff).contains(&unit) {
                    0xf0000 + u32::from(unit - 0xd800)
                } else {
                    u32::from(unit)
                })
            })
            .collect(),
    )
}

pub(crate) fn compile(pattern: &str) -> Result<Option<Matcher>> {
    if pattern.starts_with('!') && !pattern.starts_with("!(") {
        // A single negative fast-glob pattern has no positive search task.
        return Ok(None);
    }
    validate_resources(pattern)?;
    if pattern.is_empty() {
        return Err(CodedError::tool(
            "Invalid glob pattern: Patterns must be a string (non empty) or an array of strings",
        ));
    }
    let expanded = expand_ranges(pattern)?;
    let matchers = expanded
        .iter()
        .map(|pattern| {
            picomatch_rs::compile_matcher(
                &code_units(pattern),
                &picomatch_rs::CompileOptions::default(),
            )
            .map_err(|error| CodedError::tool(format!("Invalid glob pattern: {error:?}")))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(Matcher(matchers)))
}

fn validate_resources(pattern: &str) -> Result<()> {
    if pattern.encode_utf16().count() > MAX_PATTERN_UNITS {
        return Err(CodedError::tool("Glob pattern exceeds 65536 UTF-16 units."));
    }
    let mut nesting = vec![];
    let mut escaped = false;
    for c in pattern.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if matches!(c, '{' | '(' | '[') {
            nesting.push(c);
            if nesting.len() > MAX_NESTING {
                return Err(CodedError::tool("Glob pattern exceeds 128 nested groups."));
            }
        } else if matches!(c, '}' | ')' | ']')
            && matches!(
                (nesting.last(), c),
                (Some('{'), '}') | (Some('('), ')') | (Some('['), ']')
            )
        {
            nesting.pop();
        }
    }
    Ok(())
}

fn expand_ranges(pattern: &str) -> Result<Vec<String>> {
    let mut pending = vec![pattern.to_owned()];
    let mut complete = vec![];
    let mut units = pattern.encode_utf16().count();
    while let Some(output) = pending.pop() {
        let mut stack = vec![];
        let mut escaped = false;
        let mut replacement = None;
        let mut class = false;
        for (offset, c) in output.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
                continue;
            }
            if c == '[' {
                class = true;
            }
            if class {
                if c == ']' {
                    class = false;
                }
                continue;
            }
            if c == '{' {
                stack.push(offset);
            }
            if c == '}'
                && let Some(start) = stack.pop()
                && let Some(range) = range(&output[start + 1..offset])?
            {
                replacement = Some((start, offset + 1, range));
                break;
            }
        }
        let Some((start, end, values)) = replacement else {
            complete.push(output);
            continue;
        };
        units -= output.encode_utf16().count();
        for value in values {
            let next = format!("{}{value}{}", &output[..start], &output[end..]);
            validate_resources(&next)?;
            units += next.encode_utf16().count();
            if units > MAX_PATTERN_UNITS || pending.len() + complete.len() >= 4096 {
                return Err(CodedError::tool(
                    "Glob expansion exceeds 4096 patterns or 65536 UTF-16 units.",
                ));
            }
            pending.push(next);
        }
    }
    Ok(complete)
}

fn range(body: &str) -> Result<Option<Vec<String>>> {
    let parts: Vec<_> = body.split("..").collect();
    if !(2..=3).contains(&parts.len()) {
        return Ok(None);
    }
    let step = if parts.len() == 3 {
        let Ok(value) = parts[2].parse::<i128>() else {
            return Ok(None);
        };
        value.unsigned_abs().max(1)
    } else {
        1
    };
    let (start, end, numeric) = match (parts[0].parse::<i128>(), parts[1].parse::<i128>()) {
        (Ok(start), Ok(end)) => (start, end, true),
        _ => {
            let chars: Vec<Vec<char>> = parts[..2].iter().map(|s| s.chars().collect()).collect();
            if chars
                .iter()
                .any(|s| s.len() != 1 || !s[0].is_ascii_alphanumeric())
            {
                return Ok(None);
            }
            (chars[0][0] as i128, chars[1][0] as i128, false)
        }
    };
    let count = (start.abs_diff(end) / step)
        .checked_add(1)
        .ok_or_else(|| CodedError::tool("Glob range exceeds 1000 expansions."))?;
    if count > MAX_RANGE {
        return Err(CodedError::tool("Glob range exceeds 1000 expansions."));
    }
    let width = if numeric
        && parts[..2]
            .iter()
            .any(|s| s.strip_prefix('-').unwrap_or(s).starts_with('0') && s.len() > 1)
    {
        parts[0].len().max(parts[1].len())
    } else {
        0
    };
    let mut values = vec![];
    let mut value = start;
    for i in 0..count {
        values.push(if numeric {
            format!("{value:0width$}")
        } else {
            (value as u8 as char).to_string()
        });
        if i + 1 < count {
            let delta = i128::try_from(step)
                .map_err(|_| CodedError::tool("Glob range step is too large."))?;
            value = if start <= end {
                value.checked_add(delta)
            } else {
                value.checked_sub(delta)
            }
            .ok_or_else(|| CodedError::tool("Glob range is outside supported integer bounds."))?;
        }
    }
    Ok(Some(values))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    #[test]
    fn repeated_slashes_preserve_the_source_unc_prefix_rule() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../../docs/evidence/original-glob.json"))
                .expect("source fixture");
        for case in fixture["slashCases"].as_array().expect("slash cases") {
            assert_eq!(
                normalize_slashes(case["input"].as_str().expect("input")),
                case["expected"].as_str().expect("expected")
            );
        }
    }
    #[test]
    fn pattern_resources_fail_before_recursive_compilation() {
        assert!(compile(&"x".repeat(65_537)).is_err());
        assert!(compile(&format!("{}a{}", "@(".repeat(129), ")".repeat(129))).is_err());
        assert!(compile(&format!("{}a{}", "@(]".repeat(129), ")".repeat(129))).is_err());
        assert!(compile("{1..1001}").is_err());
        assert!(compile("{1..1000}{1..1000}").is_err());
        assert!(compile("{-170141183460469231731687303715884105728..170141183460469231731687303715884105727}").is_err());
    }
}
