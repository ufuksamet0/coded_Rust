use crate::{CodedError, ErrorCode, Result, paths, shell, text, types::ModeDefinition};
use std::{fs, path::Path};
use tokio_util::sync::CancellationToken;

pub async fn build_system_prompt(
    workspace: &Path,
    mode: &ModeDefinition,
    model: &str,
    provider: &str,
    extra: Option<&str>,
    cancel: &CancellationToken,
) -> Result<String> {
    let root = workspace.to_owned();
    let project = tokio::task::spawn_blocking(move || {
        let mut instructions = vec![];
        for name in [
            "CODED.md",
            "AGENTS.md",
            "CLAUDE.md",
            ".coded/instructions.md",
        ] {
            if let Ok(path) = paths::resolve_inside_with_home(&root, name, &root)
                && let Ok(bytes) = fs::read(path)
            {
                let content = String::from_utf8_lossy(&bytes);
                let content = text::js_trim(&content);
                if !content.is_empty() {
                    instructions.push(format!(
                        "## {name}\n{}",
                        text::truncate(content, 8000, "instructions truncated")
                    ));
                }
            }
        }
        let mut entries = fs::read_dir(&root)
            .into_iter()
            .flatten()
            .filter_map(std::result::Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                if (name.starts_with('.') && name != ".env.example") || name == "node_modules" {
                    return None;
                }
                Some((name, entry.file_type().is_ok_and(|kind| kind.is_dir())))
            })
            .collect::<Vec<_>>();
        // Sort raw names, as readdir does, before decorating directories.
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        let entries = entries
            .into_iter()
            .take(40)
            .map(|(name, directory)| format!("{name}{}", if directory { "/" } else { "" }))
            .collect::<Vec<_>>();
        (instructions.join("\n\n"), entries)
    });
    let (project, git) = tokio::join!(project, git_context(workspace, cancel));
    let (instructions, entries) = project.map_err(|error| {
        CodedError::caused_by(ErrorCode::Config, "Could not load project context.", error)
    })?;
    let git = git?
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not a repository".into());
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        "x86" => "ia32",
        other => other,
    };
    let release = platform_release();
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "unknown".into());
    let mut sections = vec![
        bundled_prompt_section(include_str!("../../../assets/system-base.txt")),
        format!(
            "# Environment\n- Workspace: `{}`\n- Platform: {os} {arch} ({release})\n- Shell: {shell}\n- Date: {}\n- Model: `{provider}/{model}`\n- Mode: **{}** — {}\n- Git: {git}\n- Top-level entries: {}",
            workspace.display(),
            chrono::Utc::now().format("%Y-%m-%d"),
            mode.name,
            mode.description,
            if entries.is_empty() {
                "(empty workspace)".into()
            } else {
                entries.join(", ")
            }
        ),
        bundled_prompt_section(include_str!("../../../assets/how-work.txt")),
        bundled_prompt_section(include_str!("../../../assets/tool-use.txt")),
    ];
    if !instructions.is_empty() {
        sections.push(format!("# Project instructions\nThe repository contains instructions for coding agents. Follow them unless they conflict with the user's request.\n\n{instructions}"));
    }
    sections.push(format!("# Mode\n{}", mode.prompt));
    if let Some(extra) = extra.map(text::js_trim).filter(|s| !s.is_empty()) {
        sections.push(format!("# User instructions\n{extra}"));
    }
    Ok(sections.join("\n\n"))
}

// Git on Windows may check out bundled assets with CRLF. A prompt uses
// the same stable line separators no matter where the binary was built.
fn bundled_prompt_section(input: &str) -> String {
    input.trim_end().replace("\r\n", "\n")
}

const GIT_MAX_BUFFER: usize = 1024 * 1024;

fn succeeded(result: &shell::ExecResult) -> bool {
    result.code == Some(0)
        && !result.timed_out
        && !result.aborted
        && result.stdout.len() <= GIT_MAX_BUFFER
        && result.stderr.len() <= GIT_MAX_BUFFER
}

fn git_summary(branch: &shell::ExecResult, status: Option<&shell::ExecResult>) -> Option<String> {
    if !succeeded(branch) {
        return None;
    }
    let status = status
        .filter(|result| succeeded(result))
        .map(|result| {
            text::js_trim(&result.stdout)
                .split('\n')
                .take(20)
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .unwrap_or_default();
    Some(format!(
        "{}{}",
        text::js_trim(&branch.stdout),
        if status.is_empty() {
            String::new()
        } else {
            format!(" — {status}")
        }
    ))
}

async fn git_context(workspace: &Path, cancel: &CancellationToken) -> Result<Option<String>> {
    let branch = match shell::execute(
        "git",
        &["rev-parse".into(), "--abbrev-ref".into(), "HEAD".into()],
        workspace,
        2000,
        GIT_MAX_BUFFER + 1,
        cancel,
    )
    .await
    {
        Ok(result) => result,
        Err(error) if error.code == ErrorCode::Aborted => return Err(error),
        Err(_) => return Ok(None),
    };
    if !succeeded(&branch) {
        return Ok(None);
    }
    let status = match shell::execute(
        "git",
        &["status".into(), "--short".into(), "--branch".into()],
        workspace,
        2000,
        GIT_MAX_BUFFER + 1,
        cancel,
    )
    .await
    {
        Ok(result) => Some(result),
        Err(error) if error.code == ErrorCode::Aborted => return Err(error),
        Err(_) => None,
    };
    Ok(git_summary(&branch, status.as_ref()))
}

#[cfg(unix)]
fn platform_release() -> String {
    nix::sys::utsname::uname()
        .map(|info| info.release().to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(any(windows, test))]
fn windows_release(major: u32, minor: u32, build: u32) -> String {
    format!("{major}.{minor}.{build}")
}

#[cfg(windows)]
fn platform_release() -> String {
    let version = windows_version::OsVersion::current();
    windows_release(version.major, version.minor, version.build)
}

#[cfg(not(any(unix, windows)))]
fn platform_release() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use serde_json::Value;
    #[test]
    fn bundled_assets_normalize_windows_line_endings() {
        assert_eq!(
            bundled_prompt_section("Intro\r\n\r\n- A\r\n- B\r\n"),
            "Intro\n\n- A\n- B"
        );
    }
    #[test]
    fn git_context_matches_original_success_failure_and_line_rules() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../../docs/evidence/original-prompt.json"))
                .expect("source fixture");
        let result = |value: &Value| shell::ExecResult {
            code: value["code"].as_i64().map(|n| n as i32),
            stdout: value["stdout"].as_str().expect("stdout").into(),
            stderr: String::new(),
            timed_out: value["timedOut"].as_bool().expect("timeout"),
            aborted: value["aborted"].as_bool().expect("abort"),
            duration_ms: 0,
        };
        for case in fixture["gitCases"].as_array().expect("cases") {
            let actual = git_summary(&result(&case["branch"]), Some(&result(&case["status"])));
            assert_eq!(
                serde_json::to_value(actual).expect("summary"),
                case["expected"]
            );
        }
    }
    #[test]
    fn git_metadata_rejects_output_beyond_node_execfile_default_limit() {
        let mut branch = shell::ExecResult {
            code: Some(0),
            stdout: "main".into(),
            stderr: String::new(),
            timed_out: false,
            aborted: false,
            duration_ms: 0,
        };
        let mut status = shell::ExecResult {
            code: Some(0),
            stdout: "x".repeat(GIT_MAX_BUFFER),
            stderr: String::new(),
            timed_out: false,
            aborted: false,
            duration_ms: 0,
        };
        assert!(succeeded(&status));
        status.stdout.push('x');
        assert_eq!(git_summary(&branch, Some(&status)), Some("main".into()));
        branch.stderr = "x".repeat(GIT_MAX_BUFFER + 1);
        assert_eq!(git_summary(&branch, None), None);
    }

    #[test]
    fn windows_kernel_release_uses_major_minor_and_build() {
        assert_eq!(windows_release(10, 0, 26100), "10.0.26100");
        assert_eq!(windows_release(6, 1, 7601), "6.1.7601");
        assert_eq!(windows_release(0, 0, 0), "0.0.0");
    }
}
