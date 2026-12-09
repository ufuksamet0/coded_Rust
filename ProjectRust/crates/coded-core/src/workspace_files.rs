//! Directory capability for operations that read or modify file contents.
//! The ambient operation is selecting/opening the user-granted workspace.
//! No absolute path is passed to a capability filesystem operation.
use crate::{CodedError, ErrorCode, Result, paths, text};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};

const MAX_READ: u64 = 2_000_000;

pub(crate) struct WorkspaceFiles<'a> {
    root: &'a Path,
    pub(crate) dir: Dir,
}

impl<'a> WorkspaceFiles<'a> {
    pub(crate) fn open(root: &'a Path) -> Result<Self> {
        if !root.is_absolute() {
            return Err(CodedError::config("Workspace must be an absolute path."));
        }
        let dir = Dir::open_ambient_dir(root, ambient_authority()).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Permission,
                "Could not open the workspace directory.",
                e,
            )
        })?;
        Ok(Self { root, dir })
    }

    pub(crate) fn path(&self, display: &str) -> Result<PathBuf> {
        let absolute = paths::resolve_inside(self.root, display)?;
        self.relative(&absolute)
    }

    pub(crate) fn relative(&self, absolute: &Path) -> Result<PathBuf> {
        let root = paths::normalize(self.root.to_owned());
        let path = absolute.strip_prefix(root).map_err(|_| {
            CodedError::new(ErrorCode::Permission, "Path is outside the workspace.")
        })?;
        Ok(if path.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            path.to_owned()
        })
    }

    pub(crate) fn read_text(&self, path: &Path, display: &str, max: u64) -> Result<String> {
        if !self.dir.metadata(path).is_ok_and(|m| m.is_file()) {
            return Err(CodedError::tool(format!(
                "{display} is not a regular workspace file."
            )));
        }
        let opened = self.dir.open(path).map_err(|e| {
            CodedError::caused_by(ErrorCode::Tool, format!("Could not read {display}"), e)
        })?;
        let metadata = opened.metadata().map_err(|e| {
            CodedError::caused_by(ErrorCode::Tool, format!("Could not inspect {display}"), e)
        })?;
        if !metadata.is_file() || metadata.len() > max {
            return Err(CodedError::tool(format!(
                "{display} is not a regular file within the read size limit."
            )));
        }
        let mut bytes = Vec::new();
        opened.take(max + 1).read_to_end(&mut bytes).map_err(|e| {
            CodedError::caused_by(ErrorCode::Tool, format!("Could not read {display}"), e)
        })?;
        if bytes.len() as u64 > max {
            return Err(CodedError::tool(format!(
                "{display} exceeded the read size limit."
            )));
        }
        if text::is_probably_binary(&bytes) {
            return Err(CodedError::tool(format!(
                "File appears to be binary: {display}"
            )));
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    pub(crate) fn read_for_edit(&self, path: &Path, display: &str) -> Result<String> {
        let stat = self
            .dir
            .metadata(path)
            .map_err(|_| CodedError::tool(format!("File not found: {display}")))?;
        if stat.is_dir() {
            return Err(CodedError::tool(format!(
                "{display} is a directory, not a file."
            )));
        }
        if stat.len() > MAX_READ {
            return Err(CodedError::tool(format!(
                "{display} is too large to edit ({} bytes).",
                stat.len()
            )));
        }
        self.read_text(path, display, MAX_READ)
    }

    pub(crate) fn write_text(&self, path: &Path, display: &str, body: &str) -> Result<()> {
        let source = path
            .file_name()
            .ok_or_else(|| CodedError::tool("A file name is required."))?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        self.dir.create_dir_all(parent).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Tool,
                "Could not create workspace parent directories.",
                e,
            )
        })?;
        let dir = self.dir.open_dir(parent).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Permission,
                "Could not open the workspace parent directory.",
                e,
            )
        })?;
        let permissions = match dir.symlink_metadata(source) {
            Ok(metadata) if metadata.is_file() => Some(metadata.permissions()),
            Ok(_) => {
                return Err(CodedError::new(
                    ErrorCode::Permission,
                    "Writes are only allowed to regular files, not links or directories.",
                ));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                return Err(CodedError::caused_by(
                    ErrorCode::Permission,
                    "Could not inspect the write destination.",
                    e,
                ));
            }
        };
        let mut nonce = [0_u8; 16];
        getrandom::fill(&mut nonce).map_err(|e| {
            CodedError::tool(format!("Could not allocate a unique temporary file: {e}"))
        })?;
        let name = format!(".coded-{:032x}.tmp", u128::from_le_bytes(nonce));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = dir.open_with(&name, &options).map_err(|e| {
            CodedError::caused_by(ErrorCode::Tool, "Could not create a temporary file.", e)
        })?;
        let staged = file.write_all(body.as_bytes()).and_then(|()| {
            if let Some(p) = permissions {
                file.set_permissions(p)?;
            }
            file.sync_all()
        });
        drop(file);
        let replaced = staged.and_then(|()| dir.rename(&name, &dir, source));
        if let Err(e) = replaced {
            let _ = dir.remove_file(&name);
            return Err(CodedError::caused_by(
                ErrorCode::Tool,
                format!("Could not write {display}"),
                e,
            ));
        }
        Ok(())
    }
}
