use coded_core::{
    CodedError, ErrorCode, Result, catalog,
    config::{CodedConfig, ConfigEnvironment},
    discovery::ModelDiscovery,
    modes, text,
};
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use tokio_util::sync::CancellationToken;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub struct Paint(pub bool);
impl Paint {
    pub fn code(&self, code: &str, text: &str) -> String {
        if self.0 {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.into()
        }
    }
    fn dim(&self, text: &str) -> String {
        self.code("2", text)
    }
    fn bold(&self, text: &str) -> String {
        self.code("1", text)
    }
}
fn write_error(e: std::io::Error) -> CodedError {
    CodedError::caused_by(ErrorCode::Unknown, "Could not write CLI output.", e)
}
pub fn mask_key(key: &str) -> String {
    if key.is_empty() {
        "not set".into()
    } else if key.encode_utf16().count() <= 8 {
        "••••".into()
    } else {
        let length = key.encode_utf16().count();
        format!(
            "{}…{}",
            text::utf16_slice(key, 0, 4),
            text::utf16_slice(key, length - 4, 4)
        )
    }
}
fn detail(p: &coded_core::config::ProviderConfig) -> String {
    p.api_key.as_deref().map(mask_key).unwrap_or_else(|| {
        p.base_url
            .clone()
            .unwrap_or_else(|| "API anahtarı yok".into())
    })
}
pub async fn models(
    config: &CodedConfig,
    cancel: &CancellationToken,
    paint: &Paint,
    out: &mut impl Write,
) -> Result<i32> {
    let models = ModelDiscovery::new()?.list(config, true, cancel).await?;
    if models.is_empty() {
        writeln!(
            out,
            "{}\n\n{}",
            paint.code("33", "Bağlı sağlayıcı yok."),
            paint.dim("Sağlayıcı bağlamak için: /providers veya `coded doctor`")
        )
        .map_err(write_error)?;
        return Ok(0);
    }
    writeln!(
        out,
        "{} {}\n",
        paint.bold("Models"),
        paint.dim("— provider/model (yalnızca bağlı sağlayıcılar)")
    )
    .map_err(write_error)?;
    let mut providers = Vec::new();
    for model in &models {
        if !providers.contains(&model.provider) {
            providers.push(model.provider.clone());
        }
    }
    for id in providers {
        let note = config
            .providers
            .get(&id)
            .map(|p| format!("  bağlı · {}", detail(p)))
            .unwrap_or_else(|| "  yapılandırılmamış".into());
        writeln!(
            out,
            "{} {}{}",
            paint.code("32", "●"),
            paint.bold(&id),
            paint.dim(&note)
        )
        .map_err(write_error)?;
        for model in models.iter().filter(|m| m.provider == id) {
            let mut tags = Vec::new();
            if model.model.recommended == Some(true) {
                tags.push(paint.code("32", "önerilen"));
            }
            if model.local == Some(true) {
                tags.push(paint.dim("yerel"));
            }
            tags.push(paint.dim(&format!(
                "{}k ctx",
                (model.model.context_window + 500) / 1000
            )));
            writeln!(
                out,
                "   {}  {}  {}",
                model.model.id,
                paint.dim(&model.model.label),
                tags.join(" · ")
            )
            .map_err(write_error)?;
        }
        writeln!(out).map_err(write_error)?;
    }
    writeln!(
        out,
        "{}\n{}",
        paint.dim("Model değiştir: -m provider/model veya /model"),
        paint.dim("Sağlayıcı yönetimi: /providers")
    )
    .map_err(write_error)?;
    Ok(0)
}
pub fn init_project(workspace: &Path) -> Result<PathBuf> {
    let dir = workspace.join(".coded");
    let file = dir.join("config.json");
    if file.exists() {
        return Ok(file);
    }
    std::fs::create_dir_all(&dir).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Config,
            "Could not create project configuration directory.",
            e,
        )
    })?;
    let mut temp = tempfile::NamedTempFile::new_in(&dir).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Config,
            "Could not create project configuration.",
            e,
        )
    })?;
    let template = serde_json::json!({"$schema":"https://coded.dev/config.schema.json","permissions":{"allow":[],"deny":[]},"limits":{"maxSteps":40}});
    serde_json::to_writer_pretty(&mut temp, &template).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Config,
            "Could not serialize project configuration.",
            e,
        )
    })?;
    writeln!(temp).map_err(write_error)?;
    temp.as_file().sync_all().map_err(write_error)?;
    match temp.persist_noclobber(&file) {
        Ok(_) => {}
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => {
            return Err(CodedError::caused_by(
                ErrorCode::Config,
                "Could not save project configuration.",
                e.error,
            ));
        }
    }
    Ok(file)
}
pub fn init(workspace: &Path, paint: &Paint, out: &mut impl Write) -> Result<i32> {
    let file = init_project(workspace)?;
    let relative = file.strip_prefix(workspace).unwrap_or(&file);
    writeln!(
        out,
        "{} Project config at {}\n{}",
        paint.code("32", "✓"),
        paint.bold(&relative.display().to_string()),
        paint.dim("  Commit it to share permissions and modes with your team.")
    )
    .map_err(write_error)?;
    Ok(0)
}
pub fn doctor(
    workspace: &Path,
    config: &CodedConfig,
    model_ref: &str,
    env: &ConfigEnvironment,
    paint: &Paint,
    out: &mut impl Write,
) -> Result<i32> {
    let mut lines = Vec::new();
    let mut problems = 0;
    let mut line = |mark: &str, label: &str, detail: &str| {
        if mark == "✗" {
            problems += 1;
        }
        lines.push(format!(
            "{} {label}{}",
            paint.code(
                if mark == "✓" {
                    "32"
                } else if mark == "✗" {
                    "31"
                } else {
                    "33"
                },
                mark
            ),
            if detail.is_empty() {
                String::new()
            } else {
                paint.dim(&format!("  {detail}"))
            }
        ));
    };
    // The native binary has no Node dependency. Diagnose its actual runtime.
    line(
        "✓",
        "Rust native runtime",
        &format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
    );
    line(
        if workspace.is_dir() { "✓" } else { "✗" },
        "Workspace",
        &if workspace.is_dir() {
            workspace.display().to_string()
        } else {
            format!("{} is not a directory", workspace.display())
        },
    );
    let git = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(workspace)
        .output()
        .ok()
        .filter(|o| o.status.success());
    if let Some(git) = git {
        line(
            "✓",
            "Git repository",
            String::from_utf8_lossy(&git.stdout).trim(),
        );
    } else {
        line("!", "Git repository", "not inside a git work tree");
    }
    if config.sources.is_empty() {
        line(
            "!",
            "Config",
            &format!(
                "no config files yet ({})",
                env.config_dir().join("config.json").display()
            ),
        );
    } else {
        for source in &config.sources {
            line("✓", "Config", &source.display().to_string());
        }
    }
    let presets = catalog::presets()?;
    let mut connected = false;
    for (id, p) in &config.providers {
        if catalog::is_connected(id, p, &presets) {
            connected = true;
            line("✓", &format!("Provider {id}"), &detail(p));
        }
    }
    if !connected {
        line(
            "!",
            "Sağlayıcılar",
            "hiçbiri bağlı değil — /providers ile bağlayın",
        );
    }
    let (provider, _) = catalog::parse_model_ref(model_ref);
    match config.providers.get(&provider) {
        None => line(
            "✗",
            "Model",
            &format!("{model_ref} — sağlayıcı \"{provider}\" yapılandırılmamış"),
        ),
        Some(p) if !catalog::is_connected(&provider, p, &presets) => line(
            "✗",
            "Model",
            &format!("{model_ref} — sağlayıcı \"{provider}\" bağlı değil"),
        ),
        Some(_) => line("✓", "Model", model_ref),
    }
    line(
        "✓",
        "Modes",
        &modes::list_modes(config)?
            .iter()
            .map(|m| m.id.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    );
    let sessions = env.config_dir().join("sessions");
    let writable = std::fs::create_dir_all(&sessions)
        .and_then(|_| tempfile::NamedTempFile::new_in(&sessions).map(|_| ()));
    match writable {
        Ok(()) => line("✓", "Sessions", &sessions.display().to_string()),
        Err(e) => line(
            "!",
            "Sessions",
            &format!("cannot write {}: {e}", sessions.display()),
        ),
    }
    writeln!(
        out,
        "{} {}\n\n{}",
        paint.bold("coded doctor"),
        paint.dim(&format!("v{VERSION}")),
        lines.join("\n")
    )
    .map_err(write_error)?;
    if problems == 0 {
        writeln!(
            out,
            "\n{} {}",
            paint.code("32", "Ready."),
            paint.dim("Run `coded` to start.")
        )
        .map_err(write_error)?;
    } else {
        writeln!(
            out,
            "\n{}",
            paint.code(
                "31",
                &format!(
                    "{problems} problem{} found.",
                    if problems == 1 { "" } else { "s" }
                )
            )
        )
        .map_err(write_error)?;
    }
    Ok(if problems == 0 { 0 } else { 1 })
}
