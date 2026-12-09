use crate::{
    CodedError, ErrorCode, Result,
    config::CodedConfig,
    diff::{self, UnifiedOptions},
    paths,
    providers::ToolSpec,
    shell, text,
    types::{JsonObject, ModeDefinition},
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct ToolOutput {
    pub content: String,
    pub is_error: Option<bool>,
    pub metadata: JsonObject,
}
impl ToolOutput {
    fn plain(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: None,
            metadata: Default::default(),
        }
    }
    fn error(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: Some(true),
            metadata: Default::default(),
        }
    }
    fn meta(content: String, metadata: Value) -> Self {
        Self {
            content,
            is_error: None,
            metadata: metadata.as_object().cloned().unwrap_or_default(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct ToolPreview {
    pub summary: String,
    pub diff: Option<String>,
    pub reason: Option<String>,
    pub warning: Option<String>,
}
impl ToolPreview {
    fn summary(summary: String) -> Self {
        Self {
            summary,
            diff: None,
            reason: None,
            warning: None,
        }
    }
}

#[derive(Clone)]
pub struct ToolRegistry {
    specs: Vec<ToolSpec>,
    timeout_ms: u64,
}

fn string_arg<'a>(input: &'a JsonObject, key: &str, fallback: Option<&'a str>) -> Result<&'a str> {
    match input.get(key) {
        Some(Value::String(s)) => Ok(s),
        None if fallback.is_some() => Ok(fallback.unwrap_or("")),
        _ => Err(CodedError::tool(format!(
            "Missing required string parameter \"{key}\"."
        ))),
    }
}
fn number_arg(input: &JsonObject, key: &str, fallback: f64) -> f64 {
    input
        .get(key)
        .and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        })
        .filter(|n| n.is_finite())
        .unwrap_or(fallback)
}
fn bool_arg(input: &JsonObject, key: &str) -> bool {
    input.get(key).and_then(Value::as_bool).unwrap_or(false)
}

impl ToolRegistry {
    pub fn new(config: &CodedConfig) -> Result<Self> {
        let specs =
            serde_json::from_str(include_str!("../../../assets/tools.json")).map_err(|e| {
                CodedError::caused_by(ErrorCode::Config, "Invalid bundled tool definitions.", e)
            })?;
        Ok(Self {
            specs,
            timeout_ms: config.limits.command_timeout_ms,
        })
    }
    pub fn all(&self) -> &[ToolSpec] {
        &self.specs
    }
    pub fn get(&self, name: &str) -> Option<&ToolSpec> {
        self.specs.iter().find(|s| s.name == name)
    }
    pub fn for_mode(&self, mode: &ModeDefinition) -> Vec<ToolSpec> {
        self.specs
            .iter()
            .filter(|s| mode.tools.contains(&s.name))
            .cloned()
            .collect()
    }

    pub async fn preview(
        &self,
        name: &str,
        input: &JsonObject,
        workspace: &Path,
    ) -> Result<ToolPreview> {
        let name = name.to_owned();
        let input = input.clone();
        let workspace = workspace.to_owned();
        tokio::task::spawn_blocking(move || preview(&name, &input, &workspace))
            .await
            .map_err(|e| CodedError::caused_by(ErrorCode::Tool, "Tool preview task failed.", e))?
    }
    pub async fn run(
        &self,
        name: &str,
        input: JsonObject,
        workspace: PathBuf,
        cancel: CancellationToken,
    ) -> Result<ToolOutput> {
        if cancel.is_cancelled() {
            return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
        }
        if name == "run_command" {
            let command = input
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if command.is_empty() {
                return Ok(ToolOutput::error("No command provided."));
            }
            let cwd = paths::resolve_inside(
                &workspace,
                input
                    .get("cwd")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("."),
            )?;
            let timeout = input
                .get("timeout_ms")
                .and_then(Value::as_f64)
                .unwrap_or(self.timeout_ms as f64)
                .clamp(1000.0, 600_000.0) as u64;
            let result = shell::run_shell(command, &cwd, timeout, &cancel).await?;
            let mut lines = vec![
                format!("$ {command}"),
                format!(
                    "exit code: {} ({})",
                    result
                        .code
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "none".into()),
                    text::format_duration(result.duration_ms)
                ),
            ];
            if result.timed_out {
                lines.push(format!(
                    "timed out after {}",
                    text::format_duration(timeout)
                ));
            }
            if result.aborted {
                lines.push("aborted".into());
            }
            let output = if result.stdout.is_empty() {
                result.stderr.clone()
            } else if result.stderr.is_empty() {
                result.stdout.clone()
            } else {
                format!("{}\n{}", result.stdout, result.stderr)
            };
            if !output.trim().is_empty() {
                lines.push(String::new());
                lines.push(output.trim_end().into());
            }
            return Ok(ToolOutput{content:text::truncate_middle(&lines.join("\n"),60_000,"output truncated"),is_error:Some(result.code!=Some(0)||result.timed_out),metadata:json!({"exitCode":result.code,"durationMs":result.duration_ms,"timedOut":result.timed_out,"cwd":paths::relative_display(&workspace,&cwd)}).as_object().cloned().unwrap_or_default()});
        }
        if name == "grep" {
            return grep(&input, &workspace, &cancel).await;
        }
        let name = name.to_owned();
        tokio::task::spawn_blocking(move || run_fs(&name, &input, &workspace, &cancel))
            .await
            .map_err(|e| CodedError::caused_by(ErrorCode::Tool, "File tool task failed.", e))?
    }
}

fn read_text(path: &Path) -> Result<String> {
    let bytes = fs::read(path).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Tool,
            format!("Could not read {}", path.display()),
            e,
        )
    })?;
    if text::is_probably_binary(&bytes) {
        return Err(CodedError::tool(format!(
            "File appears to be binary: {}",
            path.display()
        )));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
fn read_for_edit(path: &Path, display: &str) -> Result<String> {
    let stat =
        fs::metadata(path).map_err(|_| CodedError::tool(format!("File not found: {display}")))?;
    if stat.is_dir() {
        return Err(CodedError::tool(format!(
            "{display} is a directory, not a file."
        )));
    }
    if stat.len() > 2_000_000 {
        return Err(CodedError::tool(format!(
            "{display} is too large to edit ({} bytes).",
            stat.len()
        )));
    }
    read_text(path)
}
pub fn apply_edit(current: &str, old: &str, new: &str, replace_all: bool) -> Result<String> {
    if old.is_empty() {
        return Err(CodedError::tool("old_string must not be empty."));
    }
    let count = current.matches(old).count();
    if count == 0 {
        return Err(CodedError::tool(
            "old_string was not found in the file. Re-read the file and copy the exact text, including whitespace.",
        ));
    }
    if count > 1 && !replace_all {
        return Err(CodedError::tool(format!(
            "old_string appears {count} times. Add more surrounding context to make it unique, or set replace_all=true."
        )));
    }
    Ok(if replace_all {
        current.replace(old, new)
    } else {
        current.replacen(old, new, 1)
    })
}
fn change(display: &str, old: Option<&str>, new: &str) -> (String, String, diff::DiffStat) {
    let stat = diff::diff_stat(old.unwrap_or(""), new);
    let old_name = if old.is_none() {
        "/dev/null".into()
    } else {
        format!("a/{display}")
    };
    let new_name = format!("b/{display}");
    let difference = diff::unified_diff(
        old.unwrap_or(""),
        new,
        UnifiedOptions {
            old_name: &old_name,
            new_name: &new_name,
            max_lines: 300,
            ..Default::default()
        },
    );
    let summary = format!(
        "{} {display} (+{} −{})",
        if old.is_none() { "Create" } else { "Edit" },
        stat.added,
        stat.removed
    );
    (summary, difference, stat)
}

fn preview(name: &str, input: &JsonObject, workspace: &Path) -> Result<ToolPreview> {
    let mut p = ToolPreview::summary(match name {
        "read_file" => format!("Read {}", string_arg(input, "path", None)?),
        "list_dir" => format!("List {}", string_arg(input, "path", Some("."))?),
        "glob" => format!(
            "Find files matching {}",
            string_arg(input, "pattern", None)?
        ),
        "grep" => format!("Search for /{}/", string_arg(input, "pattern", None)?),
        "run_command" => format!(
            "Run: {}",
            input.get("command").and_then(Value::as_str).unwrap_or("")
        ),
        "write_file" | "edit_file" => {
            let display = string_arg(input, "path", None)?;
            let absolute = paths::resolve_inside(workspace, display)?;
            let old = if name == "edit_file" {
                Some(read_for_edit(&absolute, display)?)
            } else {
                read_text(&absolute).ok()
            };
            let new = if name == "write_file" {
                string_arg(input, "content", None)?.into()
            } else {
                apply_edit(
                    old.as_deref().unwrap_or(""),
                    string_arg(input, "old_string", None)?,
                    string_arg(input, "new_string", None)?,
                    bool_arg(input, "replace_all"),
                )?
            };
            let (summary, difference, _) = change(display, old.as_deref(), &new);
            return Ok(ToolPreview {
                summary,
                diff: Some(difference),
                reason: None,
                warning: None,
            });
        }
        _ => name.into(),
    });
    if name == "run_command" {
        let command = string_arg(input, "command", None)?.trim();
        if command.is_empty() || command.len() > 16 * 1024 || command.chars().any(char::is_control)
        {
            return Err(CodedError::tool(
                "Use a non-empty, single-line shell command (at most 16 KiB).",
            ));
        }
        let cwd = input
            .get("cwd")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(".");
        p.reason = Some(format!(
            "in {}",
            paths::relative_display(workspace, &paths::resolve_inside(workspace, cwd)?)
        ));
        p.warning = Some(dangerous_warning(command).unwrap_or_else(|| {
            "This shell command runs with your OS permissions. Approval applies only to this request.".into()
        }));
    }
    Ok(p)
}

fn dangerous_warning(command: &str) -> Option<String> {
    let patterns = [
        (
            r"\brm\s+(-[a-zA-Z]*[rf][a-zA-Z]*\s+)+",
            "deletes files recursively",
        ),
        (r"\bsudo\b", "runs with elevated privileges"),
        (r"\bmkfs(\.|\s)", "formats a filesystem"),
        (r"\bdd\s+if=", "writes raw disk data"),
        (
            r"\bgit\s+(push|reset\s+--hard|clean\s+-[a-zA-Z]*f)",
            "rewrites or publishes git history",
        ),
        (
            r"\bnpm\s+publish\b|\bpnpm\s+publish\b|\byarn\s+publish\b",
            "publishes a package",
        ),
        (
            r"\bdrop\s+(database|table|schema)\b",
            "drops database objects",
        ),
        (r":\s*\(\s*\)\s*\{", "contains a fork bomb"),
        (r">\s*\/dev\/(sd|disk)", "writes directly to a disk device"),
        (r"\bshutdown\b|\breboot\b", "restarts the machine"),
    ];
    patterns.iter().find_map(|(pattern, label)| {
        regress::Regex::with_flags(pattern, "i")
            .ok()
            .filter(|r| r.find(command).is_some())
            .map(|_| format!("This command {label}. Review it carefully."))
    })
}

fn should_ignore(name: &str) -> bool {
    [
        "node_modules",
        ".git",
        "dist",
        "build",
        "out",
        ".next",
        "coverage",
        ".DS_Store",
        "__pycache__",
        ".venv",
    ]
    .contains(&name)
}
fn glob_ignore(entry: &walkdir::DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy();
    if entry.depth() > 0
        && ([
            "node_modules",
            ".git",
            "dist",
            "build",
            "out",
            ".next",
            ".nuxt",
            ".turbo",
            ".venv",
            "coverage",
            "__pycache__",
            "venv",
            "target",
        ]
        .contains(&name.as_ref()))
    {
        return true;
    }
    entry.file_type().is_file()
        && (name.ends_with(".lock")
            || ["package-lock.json", "pnpm-lock.yaml", "yarn.lock"].contains(&name.as_ref()))
}
fn file_matches(
    root: &Path,
    pattern: &str,
    workspace: &Path,
    cancel: &CancellationToken,
) -> Result<Vec<String>> {
    let mut pattern = pattern;
    while let Some(rest) = pattern.strip_prefix("./") {
        pattern = rest;
    }
    // Keep the native path in the separate, validated `path` argument.
    // In a Windows glob, a backslash is an escape, not a directory separator.
    #[cfg(windows)]
    if matches!(
        Path::new(pattern).components().next(),
        Some(std::path::Component::Prefix(_) | std::path::Component::RootDir)
    ) {
        return Err(CodedError::new(
            ErrorCode::Permission,
            "Use a relative glob pattern with forward slashes; set the directory using path.",
        ));
    }
    let normalized = crate::glob_pattern::normalize_slashes(pattern);
    let pattern = normalized.as_str();
    if pattern.ends_with('/') {
        return Ok(vec![]);
    }
    let magic = pattern
        .find(['*', '?', '[', '{', '(', '\\'])
        .unwrap_or(pattern.len());
    let split = pattern[..magic].rfind('/').map_or(0, |i| i + 1);
    let prefix = &pattern[..split];
    if prefix.split('/').any(|name| {
        [
            "node_modules",
            ".git",
            "dist",
            "build",
            "out",
            ".next",
            ".nuxt",
            "coverage",
            "__pycache__",
            ".venv",
            "venv",
            "target",
            ".turbo",
        ]
        .contains(&name)
    }) {
        return Ok(vec![]);
    }
    let rebase = !prefix.is_empty();
    let search_root = if rebase {
        paths::resolve_inside_with_home(workspace, &root.join(prefix).to_string_lossy(), workspace)?
    } else {
        root.to_owned()
    };
    let Some(matcher) =
        crate::glob_pattern::compile(if rebase { &pattern[split..] } else { pattern })?
    else {
        return Ok(vec![]);
    };
    let search_pattern = if rebase { &pattern[split..] } else { pattern };
    let max_depth = if search_pattern.contains("**") {
        usize::MAX
    } else {
        search_pattern.split('/').count()
    };
    let mut matches = Vec::new();
    for entry in walkdir::WalkDir::new(&search_root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !glob_ignore(e))
    {
        if cancel.is_cancelled() {
            return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
        }
        let Ok(entry) = entry else {
            continue;
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let relative = paths::relative_display(&search_root, entry.path());
        if matcher.is_match(&relative)? {
            matches.push(if rebase {
                format!("{prefix}{relative}")
            } else {
                relative
            });
        }
    }
    matches.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Ok(matches)
}

fn run_fs(
    name: &str,
    input: &JsonObject,
    workspace: &Path,
    cancel: &CancellationToken,
) -> Result<ToolOutput> {
    if cancel.is_cancelled() {
        return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
    }
    match name {
        "read_file" => {
            let display = string_arg(input, "path", None)?;
            let absolute = paths::resolve_inside(workspace, display)?;
            let stat = match fs::metadata(&absolute) {
                Ok(s) => s,
                Err(_) => return Ok(ToolOutput::error(format!("File not found: {display}"))),
            };
            if stat.is_dir() {
                return Ok(ToolOutput::error(format!(
                    "{display} is a directory. Use list_dir instead."
                )));
            }
            if stat.len() > 2_000_000 {
                return Ok(ToolOutput::error(format!(
                    "{display} is {} bytes, too large to read at once. Use grep to find the relevant section, then read with offset/limit.",
                    stat.len()
                )));
            }
            let content = read_text(&absolute)?;
            let lines: Vec<&str> = content.split('\n').collect();
            let offset = number_arg(input, "offset", 1.0).floor().max(1.0) as usize;
            let limit = number_arg(input, "limit", 2000.0)
                .floor()
                .clamp(1.0, 5000.0) as usize;
            if offset > lines.len() {
                return Ok(ToolOutput::error(format!(
                    "{display} has {} lines; offset {offset} is past the end.",
                    lines.len()
                )));
            }
            let end = (offset - 1).saturating_add(limit).min(lines.len());
            let slice = &lines[offset - 1..end];
            let numbered = text::with_line_numbers(&slice.join("\n"), offset);
            let suffix = if end < lines.len() {
                format!(
                    "\n\n… {} more lines. Read again with offset={}.",
                    lines.len() - end,
                    offset + slice.len()
                )
            } else {
                String::new()
            };
            Ok(ToolOutput::meta(
                text::truncate(&numbered, 120_000, "truncated") + &suffix,
                json!({"path":display,"lines":slice.len(),"totalLines":lines.len()}),
            ))
        }
        "list_dir" => {
            let display = string_arg(input, "path", Some("."))?;
            let root = paths::resolve_inside(workspace, display)?;
            let depth = number_arg(input, "depth", 2.0).floor().clamp(1.0, 3.0) as usize;
            let mut lines = vec![];
            let mut truncated = false;
            fn walk(
                dir: &Path,
                prefix: &str,
                level: usize,
                depth: usize,
                lines: &mut Vec<String>,
                truncated: &mut bool,
                cancel: &CancellationToken,
            ) -> Result<()> {
                if level > depth || *truncated {
                    return Ok(());
                }
                if cancel.is_cancelled() {
                    return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
                }
                let mut entries = match fs::read_dir(dir) {
                    Ok(e) => e.filter_map(std::result::Result::ok).collect::<Vec<_>>(),
                    Err(_) => {
                        lines.push(format!("{prefix}(unreadable)"));
                        return Ok(());
                    }
                };
                entries.sort_by(|a, b| {
                    let ad = a.file_type().is_ok_and(|t| t.is_dir());
                    let bd = b.file_type().is_ok_and(|t| t.is_dir());
                    bd.cmp(&ad).then_with(|| a.file_name().cmp(&b.file_name()))
                });
                for entry in entries {
                    if lines.len() >= 300 {
                        *truncated = true;
                        return Ok(());
                    }
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if should_ignore(&name) {
                        continue;
                    }
                    if entry.file_type().is_ok_and(|t| t.is_dir()) {
                        lines.push(format!("{prefix}{name}/"));
                        walk(
                            &entry.path(),
                            &format!("{prefix}  "),
                            level + 1,
                            depth,
                            lines,
                            truncated,
                            cancel,
                        )?;
                    } else {
                        lines.push(format!("{prefix}{name}"));
                    }
                }
                Ok(())
            }
            walk(&root, "", 1, depth, &mut lines, &mut truncated, cancel)?;
            if lines.is_empty() {
                return Ok(ToolOutput::plain(format!("{display} is empty.")));
            }
            let header = if display == "." {
                workspace
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            } else {
                display.into()
            };
            Ok(ToolOutput::meta(
                format!(
                    "{header}/\n{}{}",
                    lines.join("\n"),
                    if truncated {
                        "\n… listing truncated at 300 entries. Use glob or a deeper path."
                    } else {
                        ""
                    }
                ),
                json!({"path":display,"entries":lines.len(),"truncated":truncated}),
            ))
        }
        "glob" => {
            let pattern = string_arg(input, "pattern", None)?;
            let root = paths::resolve_inside(workspace, string_arg(input, "path", Some("."))?)?;
            let matches = match file_matches(&root, pattern, workspace, cancel) {
                Ok(m) => m,
                Err(e) if e.code == ErrorCode::Tool => return Ok(ToolOutput::error(e.message)),
                Err(e) => return Err(e),
            };
            if matches.is_empty() {
                return Ok(ToolOutput::plain(format!(
                    "No files matched \"{pattern}\"."
                )));
            }
            let relative = paths::relative_display(workspace, &root);
            let limited = matches
                .iter()
                .take(200)
                .map(|m| {
                    if relative == "." {
                        m.clone()
                    } else {
                        format!("{relative}/{m}")
                    }
                })
                .collect::<Vec<_>>();
            let suffix = if matches.len() > limited.len() {
                format!("\n… {} more matches.", matches.len() - limited.len())
            } else {
                String::new()
            };
            Ok(ToolOutput::meta(
                limited.join("\n") + &suffix,
                json!({"count":matches.len()}),
            ))
        }
        "write_file" | "edit_file" => {
            let display = string_arg(input, "path", None)?;
            let absolute = paths::resolve_inside(workspace, display)?;
            let old = if name == "edit_file" {
                Some(read_for_edit(&absolute, display)?)
            } else {
                read_text(&absolute).ok()
            };
            let new = if name == "write_file" {
                string_arg(input, "content", None)?.to_owned()
            } else {
                let old_string = string_arg(input, "old_string", None)?;
                let new_string = string_arg(input, "new_string", None)?;
                if old_string == new_string {
                    return Ok(ToolOutput::error(
                        "old_string and new_string are identical; nothing to do.",
                    ));
                }
                apply_edit(
                    old.as_deref().unwrap_or(""),
                    old_string,
                    new_string,
                    bool_arg(input, "replace_all"),
                )?
            };
            if name == "write_file" && new.encode_utf16().count() > 5_000_000 {
                return Ok(ToolOutput::error(
                    "Refusing to write more than 5MB in one call.",
                ));
            }
            if cancel.is_cancelled() {
                return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
            }
            // Recheck immediately before mutation; the tools never intentionally escape the workspace.
            paths::resolve_inside(workspace, display)?;
            if let Some(parent) = absolute.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    CodedError::caused_by(
                        ErrorCode::Tool,
                        "Could not create parent directories.",
                        e,
                    )
                })?;
            }
            fs::write(&absolute, &new).map_err(|e| {
                CodedError::caused_by(ErrorCode::Tool, format!("Could not write {display}"), e)
            })?;
            let (_, difference, stat) = change(display, old.as_deref(), &new);
            let content = if name == "write_file" {
                format!(
                    "{} {display} (+{} −{}, {} lines).",
                    if old.is_none() { "Created" } else { "Updated" },
                    stat.added,
                    stat.removed,
                    new.split('\n').count()
                )
            } else {
                format!("Updated {display} (+{} −{}).", stat.added, stat.removed)
            };
            let mut meta =
                json!({"path":display,"diff":difference,"added":stat.added,"removed":stat.removed});
            if name == "write_file" {
                meta["created"] = json!(old.is_none());
            }
            Ok(ToolOutput::meta(content, meta))
        }
        _ => Err(CodedError::tool(format!("Unknown tool \"{name}\"."))),
    }
}

async fn grep(
    input: &JsonObject,
    workspace: &Path,
    cancel: &CancellationToken,
) -> Result<ToolOutput> {
    let pattern = string_arg(input, "pattern", None)?;
    let root = paths::resolve_inside(workspace, string_arg(input, "path", Some("."))?)?;
    let sensitive = bool_arg(input, "case_sensitive");
    let max = number_arg(input, "max_results", 80.0)
        .floor()
        .clamp(1.0, 300.0) as usize;
    let regex = match regress::Regex::with_flags(pattern, if sensitive { "" } else { "i" }) {
        Ok(r) => r,
        Err(e) => {
            return Ok(ToolOutput::error(format!(
                "Invalid regular expression: {e}"
            )));
        }
    };
    let mut args = vec![
        "--line-number".into(),
        "--no-heading".into(),
        "--color".into(),
        "never".into(),
        "--max-columns".into(),
        "400".into(),
        "--max-count".into(),
        "20".into(),
    ];
    if !sensitive {
        args.push("--ignore-case".into());
    }
    if let Some(glob) = input.get("glob").and_then(Value::as_str) {
        args.extend(["-g".into(), glob.into()]);
    }
    args.extend(["--".into(), pattern.into()]);
    let rg = shell::execute("rg", &args, &root, 20_000, 12 * 1024 * 1024, cancel).await?;
    if rg.aborted {
        return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
    }
    if rg.code == Some(1) {
        return Ok(ToolOutput::plain(format!("No matches for /{pattern}/.")));
    }
    if rg.code == Some(0) || !rg.stdout.is_empty() {
        let lines: Vec<&str> = rg
            .stdout
            .trim()
            .split('\n')
            .filter(|l| !l.is_empty())
            .collect();
        if lines.is_empty() {
            return Ok(ToolOutput::plain("No matches."));
        }
        let suffix = if lines.len() > max {
            format!("\n… {} more matches.", lines.len() - max)
        } else {
            String::new()
        };
        return Ok(ToolOutput::meta(
            lines[..lines.len().min(max)].join("\n") + &suffix,
            json!({"count":lines.len()}),
        ));
    }
    let pattern = pattern.to_owned();
    let glob = input
        .get("glob")
        .and_then(Value::as_str)
        .unwrap_or("**/*")
        .to_owned();
    let cancel = cancel.clone();
    tokio::task::spawn_blocking(move || {
        let files = file_matches(&root, &glob, &root, &cancel)?;
        let mut results = Vec::new();
        let mut scanned = 0;
        for file in files.iter().take(4000) {
            if cancel.is_cancelled() {
                return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
            }
            if results.len() >= max {
                break;
            }
            let absolute = paths::resolve_inside(&root, file)?;
            if fs::metadata(&absolute)
                .ok()
                .is_none_or(|m| m.len() > 1_000_000)
            {
                continue;
            }
            let Ok(content) = read_text(&absolute) else {
                continue;
            };
            scanned += 1;
            for (i, line) in content.split('\n').enumerate() {
                if results.len() >= max {
                    break;
                }
                if line.encode_utf16().count() > 1000 {
                    continue;
                }
                if regex.find(line).is_some() {
                    results.push(format!(
                        "{file}:{}: {}",
                        i + 1,
                        text::utf16_slice(line.trim(), 0, 300)
                    ));
                }
            }
        }
        if results.is_empty() {
            return Ok(ToolOutput::plain(format!(
                "No matches for /{pattern}/ in {scanned} files."
            )));
        }
        let suffix = if results.len() >= max {
            format!("\n… stopped at {max} matches.")
        } else {
            String::new()
        };
        Ok(ToolOutput::meta(
            results.join("\n") + &suffix,
            json!({"count":results.len(),"scanned":scanned}),
        ))
    })
    .await
    .map_err(|e| CodedError::caused_by(ErrorCode::Tool, "Search task failed.", e))?
}
