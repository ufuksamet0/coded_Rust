use crate::{
    CodedError, ErrorCode, Result, paths,
    types::{ChatMessage, SessionData, SessionMeta, Usage},
};
use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

/// Unique sibling temporary file prevents concurrent saves from sharing a .tmp name.
/// Persist performs replacement without exposing a partially written target.
pub fn atomic_json<T: Serialize>(path: &Path, value: &T, trailing_newline: bool) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| CodedError::config("A parent directory is required."))?;
    fs::create_dir_all(parent).map_err(|e| {
        CodedError::caused_by(ErrorCode::Config, "Could not create data directory.", e)
    })?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Config,
            "Could not create temporary data file.",
            e,
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| {
                CodedError::caused_by(ErrorCode::Config, "Could not restrict data permissions.", e)
            })?;
    }
    serde_json::to_writer_pretty(file.as_file_mut(), value)
        .map_err(|e| CodedError::caused_by(ErrorCode::Config, "Could not serialize data.", e))?;
    if trailing_newline {
        file.write_all(b"\n").map_err(|e| {
            CodedError::caused_by(ErrorCode::Config, "Could not finish data file.", e)
        })?;
    }
    file.as_file()
        .sync_all()
        .map_err(|e| CodedError::caused_by(ErrorCode::Config, "Could not sync data file.", e))?;
    file.persist(path).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Config,
            "Could not atomically replace data file.",
            e.error,
        )
    })?;
    #[cfg(unix)]
    {
        fs::File::open(parent)
            .and_then(|f| f.sync_all())
            .map_err(|e| {
                CodedError::caused_by(ErrorCode::Config, "Could not sync data directory.", e)
            })?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct SessionStore {
    workspace: PathBuf,
    directory: PathBuf,
}

#[derive(Debug, Default, Clone)]
pub struct SaveSession {
    pub id: Option<String>,
    pub title: String,
    pub model: String,
    pub mode: String,
    pub created_at: Option<String>,
    pub parent_id: Option<String>,
    pub usage: Option<Usage>,
}

fn check_id(id: &str) -> Result<()> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(CodedError::config(format!("Invalid session id \"{id}\".")));
    }
    Ok(())
}

impl SessionStore {
    pub fn new(workspace: PathBuf, config_dir: &Path) -> Self {
        let directory = config_dir
            .join("sessions")
            .join(paths::project_key(&workspace.to_string_lossy()));
        Self {
            workspace,
            directory,
        }
    }
    pub fn path(&self) -> &Path {
        &self.directory
    }
    pub fn list(&self) -> Result<Vec<SessionMeta>> {
        let entries = match fs::read_dir(&self.directory) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => {
                return Err(CodedError::caused_by(
                    ErrorCode::Config,
                    "Could not list sessions.",
                    e,
                ));
            }
        };
        let mut sessions = vec![];
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|s| s != "json") {
                continue;
            }
            // Corrupt JSON is skipped, as in the original. Do not follow a foreign symlink.
            if entry.file_type().is_ok_and(|t| t.is_symlink()) {
                continue;
            }
            if let Ok(data) = fs::read(&path).and_then(|bytes| {
                serde_json::from_slice::<SessionData>(&bytes).map_err(std::io::Error::other)
            }) && check_id(&data.meta.id).is_ok()
            {
                sessions.push(data.meta);
            }
        }
        sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(sessions)
    }
    pub fn load(&self, id: &str) -> Result<SessionData> {
        check_id(id)?;
        let target = self.directory.join(format!("{id}.json"));
        if fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(CodedError::config(
                "Refusing to load a symlinked session file.",
            ));
        }
        let bytes = fs::read(&target).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Config,
                format!("Could not load session \"{id}\"."),
                e,
            )
        })?;
        serde_json::from_slice(&bytes).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Config,
                format!("Could not load session \"{id}\": invalid data."),
                e,
            )
        })
    }
    pub fn latest(&self) -> Result<Option<SessionData>> {
        self.list()?.first().map(|s| self.load(&s.id)).transpose()
    }
    pub fn delete(&self, id: &str) -> Result<()> {
        check_id(id)?;
        match fs::remove_file(self.directory.join(format!("{id}.json"))) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(CodedError::caused_by(
                ErrorCode::Config,
                "Could not delete session.",
                e,
            )),
        }
    }
    pub fn save(&self, messages: &[ChatMessage], options: SaveSession) -> Result<SessionMeta> {
        if let Some(id) = &options.id {
            check_id(id)?;
        }
        let now = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        let existing = options.id.as_deref().and_then(|id| self.load(id).ok());
        let id = match options.id {
            Some(id) => id,
            None => {
                let mut random = [0u8; 3];
                getrandom::fill(&mut random).map_err(|e| {
                    CodedError::config(format!("Could not create session identifier: {e}"))
                })?;
                format!(
                    "{}-{:02x}{:02x}{:02x}",
                    now.replace([':', '.'], "-"),
                    random[0],
                    random[1],
                    random[2]
                )
            }
        };
        let title = if !options.title.is_empty() {
            options.title
        } else {
            existing
                .as_ref()
                .map(|d| d.meta.title.clone())
                .unwrap_or_else(|| "Untitled session".into())
        };
        let meta = SessionMeta {
            id,
            title,
            created_at: existing
                .as_ref()
                .map(|d| d.meta.created_at.clone())
                .or(options.created_at)
                .unwrap_or_else(|| now.clone()),
            updated_at: now,
            workspace: self.workspace.to_string_lossy().into_owned(),
            model: options.model,
            mode: options.mode,
            parent_id: options
                .parent_id
                .or_else(|| existing.as_ref().and_then(|d| d.meta.parent_id.clone())),
        };
        let data = SessionData {
            meta: meta.clone(),
            messages: messages.to_vec(),
            usage: options.usage.or_else(|| existing.and_then(|d| d.usage)),
        };
        atomic_json(
            &self.directory.join(format!("{}.json", meta.id)),
            &data,
            false,
        )?;
        Ok(meta)
    }
}

pub fn session_title(input: &str) -> String {
    let cleaned = input.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return "Untitled session".into();
    }
    let utf16: Vec<u16> = cleaned.encode_utf16().collect();
    if utf16.len() > 64 {
        format!("{}…", String::from_utf16_lossy(&utf16[..61]))
    } else {
        cleaned
    }
}
