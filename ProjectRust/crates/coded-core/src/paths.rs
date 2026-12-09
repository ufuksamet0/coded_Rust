use crate::{CodedError, ErrorCode, Result};
use std::{
    env,
    ffi::OsString,
    path::{Component, Path, PathBuf},
};

pub fn expand_home(input: &str, home: &Path) -> PathBuf {
    if input == "~" {
        home.to_owned()
    } else if let Some(tail) = input.strip_prefix("~/") {
        home.join(tail)
    } else {
        PathBuf::from(input)
    }
}

pub fn normalize_workspace(input: &Path, cwd: &Path) -> PathBuf {
    normalize(if input.is_absolute() {
        input.to_owned()
    } else {
        cwd.join(input)
    })
}

pub fn normalize(path: PathBuf) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn process_home() -> Result<PathBuf> {
    // std's home_dir follows native Windows profile discovery as well as Unix HOME.
    std::env::home_dir()
        .ok_or_else(|| CodedError::config("Could not determine the user home directory."))
}

pub fn config_dir() -> Result<PathBuf> {
    let home = process_home()?;
    Ok(env::var("CODED_HOME")
        .map(|v| expand_home(&v, &home))
        .unwrap_or_else(|_| home.join(".coded")))
}

/// Resolves symlinks through the nearest existing ancestor, including writes to new files.
fn real_ancestor(path: &Path) -> std::io::Result<PathBuf> {
    match std::fs::canonicalize(path) {
        Ok(real) => Ok(real),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let parent = path.parent().ok_or(error)?;
            let name = path
                .file_name()
                .ok_or_else(|| std::io::Error::other("Missing path component"))?;
            // A dangling symlink is not an ordinary missing file; never treat it as safe.
            if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(std::io::Error::other("Dangling symlink"));
            }
            Ok(real_ancestor(parent)?.join(name))
        }
        Err(error) => Err(error),
    }
}

pub fn resolve_inside(workspace: &Path, input: &str) -> Result<PathBuf> {
    resolve_inside_with_home(workspace, input, &process_home()?)
}

pub fn resolve_inside_with_home(workspace: &Path, input: &str, home: &Path) -> Result<PathBuf> {
    if input.is_empty() {
        return Err(CodedError::tool("A non-empty path is required."));
    }
    if !workspace.is_absolute() {
        return Err(CodedError::config("Workspace must be an absolute path."));
    }
    let expanded = expand_home(input, home);
    let target = normalize_workspace(&expanded, workspace);
    let root = normalize(workspace.to_owned());
    if !target.starts_with(&root) {
        return Err(CodedError::new(
            ErrorCode::Permission,
            format!(
                "Path \"{input}\" is outside the workspace ({}). Refusing to access it.",
                workspace.display()
            ),
        ));
    }
    let real_root = std::fs::canonicalize(&root).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Permission,
            "Could not inspect workspace directory safely.",
            e,
        )
    })?;
    if !std::fs::metadata(&real_root).is_ok_and(|m| m.is_dir()) {
        return Err(CodedError::new(
            ErrorCode::Permission,
            "Workspace must be an existing directory.",
        ));
    }
    let real_target = real_ancestor(&target).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Permission,
            "Could not inspect target path safely.",
            e,
        )
    })?;
    if !real_target.starts_with(real_root) {
        return Err(CodedError::new(
            ErrorCode::Permission,
            format!(
                "Path \"{input}\" resolves outside the workspace ({}). Refusing to access it.",
                workspace.display()
            ),
        ));
    }
    Ok(target)
}

pub fn relative_display(workspace: &Path, absolute: &Path) -> String {
    match absolute.strip_prefix(workspace) {
        Ok(path) if path.as_os_str().is_empty() => ".".into(),
        Ok(path) => path
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/"),
        Err(_) => absolute
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/"),
    }
}

fn base36(mut value: u64) -> String {
    if value == 0 {
        return "0".into();
    }
    let mut digits = Vec::new();
    while value > 0 {
        digits.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(value % 36) as usize] as char);
        value /= 36;
    }
    digits.iter().rev().collect()
}

/// Deliberately uses UTF-16 code units and signed overflow to match JavaScript.
pub fn project_key(workspace: &str) -> String {
    project_key_for_platform(workspace, cfg!(windows))
}

fn project_key_for_platform(workspace: &str, windows: bool) -> String {
    // Node's basename preserves literal `.` and `..`; Path::file_name normalizes
    // these components. On Windows, Node also excludes a leading drive prefix.
    let start = if windows
        && workspace.as_bytes().get(1) == Some(&b':')
        && workspace.as_bytes()[0].is_ascii_alphabetic()
    {
        2
    } else {
        0
    };
    let is_separator = |c| c == '/' || (windows && c == '\\');
    let name = workspace[start..]
        .trim_end_matches(is_separator)
        .rsplit(is_separator)
        .next()
        .unwrap_or("");
    // JS's non-Unicode regexp replaces both halves of a surrogate pair independently.
    let mut base: String = name
        .encode_utf16()
        .map(|u| {
            if u < 128 && ((u as u8).is_ascii_alphanumeric() || b"._-".contains(&(u as u8))) {
                char::from(u as u8)
            } else {
                '-'
            }
        })
        .collect();
    if base.is_empty() {
        base = "project".into();
    }
    let hash = workspace
        .encode_utf16()
        .fold(0_i32, |h, u| h.wrapping_mul(31).wrapping_add(i32::from(u)));
    format!("{base}-{}", base36(i64::from(hash).unsigned_abs()))
}

pub fn os_env(key: &str) -> Option<OsString> {
    env::var_os(key)
}

#[cfg(test)]
mod project_key_tests {
    #[test]
    #[allow(clippy::expect_used)]
    fn both_platform_basename_rules_match_executed_original() {
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../tests/original-fixtures.json"))
                .expect("original oracle");
        for (fixture, windows) in [("projectKeys", false), ("projectKeysWindows", true)] {
            for row in data[fixture].as_array().expect("key fixtures") {
                let input = row["input"].as_str().expect("input");
                assert_eq!(
                    super::project_key_for_platform(input, windows),
                    row["output"].as_str().expect("output"),
                    "{fixture}: {input:?}"
                );
            }
        }
    }
}
