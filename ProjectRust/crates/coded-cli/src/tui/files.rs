//! File mention catalog and bounded, memoized preview.
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub const PREVIEW_BYTE_LIMIT: usize = 64 * 1024;

pub fn scan(workspace: &Path) -> Vec<String> {
    let mut files = BTreeMap::new();
    for entry in walkdir::WalkDir::new(workspace)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let name = entry.file_name().to_string_lossy();
            !name.starts_with('.')
                && (!entry.file_type().is_file() || !name.ends_with(".lock"))
                && (!entry.file_type().is_dir()
                    || !["node_modules", "dist", "build", "out", "coverage"]
                        .contains(&name.as_ref()))
        })
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
    {
        if let Ok(relative) = entry.path().strip_prefix(workspace) {
            let path = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            files.insert(path.encode_utf16().collect::<Vec<_>>(), path);
            if files.len() > 4000 {
                files.pop_last();
            }
        }
    }
    files.into_values().collect()
}

pub fn mention(prefix: &str) -> Option<(usize, &str)> {
    let start = prefix.rfind('@')?;
    if start > 0
        && !prefix[..start]
            .chars()
            .next_back()
            .is_some_and(super::commands::js_whitespace)
    {
        return None;
    }
    let query = &prefix[start + 1..];
    (!query
        .chars()
        .any(|c| c == '@' || super::commands::js_whitespace(c)))
    .then_some((start, query))
}

pub fn matches<'a>(files: &'a [String], query: &str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    files
        .iter()
        .filter(|file| file.to_lowercase().contains(&query))
        .take(8)
        .map(String::as_str)
        .collect()
}

#[derive(Debug)]
pub struct FilePreview {
    pub file: String,
    pub lines: Vec<String>,
    pub truncated: bool,
    pub byte_limited: bool,
}
pub fn preview(workspace: &Path, candidate: &str) -> Option<FilePreview> {
    // Prefix avoids treating a literal catalog filename beginning with ~ as home expansion.
    let path = coded_core::paths::resolve_inside_with_home(
        workspace,
        &format!("./{candidate}"),
        workspace,
    )
    .ok()?;
    if !std::fs::symlink_metadata(&path).ok()?.file_type().is_file() {
        return None;
    }
    let file = File::open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(PREVIEW_BYTE_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    let byte_limited = bytes.len() > PREVIEW_BYTE_LIMIT;
    bytes.truncate(PREVIEW_BYTE_LIMIT);
    let text = String::from_utf8_lossy(&bytes);
    let mut lines = text.split('\n');
    let first = lines.by_ref().take(10).map(str::to_owned).collect();
    Some(FilePreview {
        file: candidate.into(),
        lines: first,
        truncated: byte_limited || lines.next().is_some(),
        byte_limited,
    })
}

#[derive(Default)]
pub struct PreviewCache {
    key: Option<(PathBuf, String, String)>,
    value: Option<FilePreview>,
}
impl PreviewCache {
    pub fn clear(&mut self) {
        self.key = None;
        self.value = None;
    }
    pub fn value(&self) -> Option<&FilePreview> {
        self.value.as_ref()
    }
    pub fn update(&mut self, workspace: &Path, files: &[String], prefix: &str, selected: usize) {
        let Some((_, query)) = mention(prefix) else {
            self.clear();
            return;
        };
        let choices = matches(files, query);
        let candidate = choices
            .get(selected.min(choices.len().saturating_sub(1)))
            .copied()
            .or_else(|| {
                if query.is_empty() {
                    None
                } else {
                    files
                        .iter()
                        .find(|file| file.as_str() == query)
                        .or_else(|| {
                            files
                                .iter()
                                .find(|file| file.ends_with(&format!("/{query}")))
                        })
                        .map(String::as_str)
                }
            });
        let Some(candidate) = candidate else {
            self.clear();
            return;
        };
        if self
            .key
            .as_ref()
            .is_some_and(|(old_workspace, old_query, old_file)| {
                old_workspace == workspace && old_query == query && old_file == candidate
            })
        {
            return;
        }
        self.key = Some((workspace.into(), query.into(), candidate.into()));
        self.value = preview(workspace, candidate);
    }
}
