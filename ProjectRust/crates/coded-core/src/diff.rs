use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffKind {
    #[serde(rename = " ")]
    Equal,
    #[serde(rename = "+")]
    Added,
    #[serde(rename = "-")]
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    #[serde(rename = "type")]
    pub kind: DiffKind,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_line: Option<usize>,
}
impl DiffKind {
    pub fn marker(&self) -> char {
        match self {
            Self::Equal => ' ',
            Self::Added => '+',
            Self::Removed => '-',
        }
    }
}

fn lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return vec![];
    }
    let normalized = text.replace("\r\n", "\n");
    let mut result: Vec<String> = normalized.split('\n').map(str::to_owned).collect();
    if result.last().is_some_and(|s| s.is_empty()) {
        result.pop();
    }
    result
}

pub fn diff_lines(before: &str, after: &str) -> Vec<DiffLine> {
    let a = lines(before);
    let b = lines(after);
    let prefix = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let left = &a[prefix..a.len() - suffix];
    let right = &b[prefix..b.len() - suffix];
    let mut changes: Vec<(DiffKind, &str)> = a[..prefix]
        .iter()
        .map(|s| (DiffKind::Equal, s.as_str()))
        .collect();
    let cells = (left.len() + 1).checked_mul(right.len() + 1);
    if cells.is_none_or(|n| n > 1_500_000) {
        changes.extend(left.iter().map(|s| (DiffKind::Removed, s.as_str())));
        changes.extend(right.iter().map(|s| (DiffKind::Added, s.as_str())));
    } else {
        let width = right.len() + 1;
        let mut table = vec![0u32; (left.len() + 1) * width];
        for i in (0..left.len()).rev() {
            for j in (0..right.len()).rev() {
                table[i * width + j] = if left[i] == right[j] {
                    table[(i + 1) * width + j + 1] + 1
                } else {
                    table[(i + 1) * width + j].max(table[i * width + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < left.len() && j < right.len() {
            if left[i] == right[j] {
                changes.push((DiffKind::Equal, &left[i]));
                i += 1;
                j += 1;
            } else if table[(i + 1) * width + j] >= table[i * width + j + 1] {
                changes.push((DiffKind::Removed, &left[i]));
                i += 1;
            } else {
                changes.push((DiffKind::Added, &right[j]));
                j += 1;
            }
        }
        changes.extend(left[i..].iter().map(|s| (DiffKind::Removed, s.as_str())));
        changes.extend(right[j..].iter().map(|s| (DiffKind::Added, s.as_str())));
    }
    changes.extend(
        a[a.len() - suffix..]
            .iter()
            .map(|s| (DiffKind::Equal, s.as_str())),
    );
    let (mut old, mut new) = (1, 1);
    changes
        .into_iter()
        .map(|(kind, text)| {
            let old_line = (kind != DiffKind::Added).then_some(old);
            let new_line = (kind != DiffKind::Removed).then_some(new);
            if old_line.is_some() {
                old += 1;
            }
            if new_line.is_some() {
                new += 1;
            }
            DiffLine {
                kind,
                text: text.into(),
                old_line,
                new_line,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DiffStat {
    pub added: usize,
    pub removed: usize,
}
pub fn diff_stat(before: &str, after: &str) -> DiffStat {
    let mut out = DiffStat {
        added: 0,
        removed: 0,
    };
    for line in diff_lines(before, after) {
        match line.kind {
            DiffKind::Added => out.added += 1,
            DiffKind::Removed => out.removed += 1,
            _ => {}
        }
    }
    out
}

pub struct UnifiedOptions<'a> {
    pub context: usize,
    pub old_name: &'a str,
    pub new_name: &'a str,
    pub max_lines: usize,
}
impl Default for UnifiedOptions<'_> {
    fn default() -> Self {
        Self {
            context: 3,
            old_name: "a",
            new_name: "b",
            max_lines: 400,
        }
    }
}

pub fn unified_diff(before: &str, after: &str, options: UnifiedOptions<'_>) -> String {
    let lines = diff_lines(before, after);
    let mut out = vec![
        format!("--- {}", options.old_name),
        format!("+++ {}", options.new_name),
    ];
    let mut index = 0;
    let mut rendered = 0;
    while index < lines.len() {
        while index < lines.len()
            && lines[index].kind == DiffKind::Equal
            && !lines[index.saturating_sub(options.context)
                ..(index + options.context + 1).min(lines.len())]
                .iter()
                .any(|l| l.kind != DiffKind::Equal)
        {
            index += 1;
        }
        if index == lines.len() {
            break;
        }
        let start = index.saturating_sub(options.context);
        let mut end = index;
        while end < lines.len() {
            if lines[end].kind != DiffKind::Equal {
                end += 1;
                let has_more = lines[end..(end + options.context * 2).min(lines.len())]
                    .iter()
                    .any(|l| l.kind != DiffKind::Equal);
                if !has_more {
                    break;
                }
            } else {
                end += 1;
            }
        }
        end = (end + options.context).min(lines.len());
        let slice = &lines[start..end];
        let old_start = slice.iter().find_map(|l| l.old_line).unwrap_or(0);
        let new_start = slice.iter().find_map(|l| l.new_line).unwrap_or(0);
        let old_count = slice.iter().filter(|l| l.kind != DiffKind::Added).count();
        let new_count = slice.iter().filter(|l| l.kind != DiffKind::Removed).count();
        out.push(format!(
            "@@ -{old_start},{old_count} +{new_start},{new_count} @@"
        ));
        for line in slice {
            if rendered >= options.max_lines {
                break;
            }
            out.push(format!("{}{}", line.kind.marker(), line.text));
            rendered += 1;
        }
        index = end;
    }
    if rendered >= options.max_lines {
        out.push("… diff truncated …".into());
    }
    out.join("\n")
}
