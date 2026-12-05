use crate::{CodedError, ErrorCode, Result, catalog, paths, types::Modes};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    fmt, fs,
    path::{Path, PathBuf},
};

pub const DEFAULT_MODEL: &str = "anthropic/claude-sonnet-4-5";

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(rename = "baseURL", default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<IndexMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl fmt::Debug for ProviderConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderConfig")
            .field("protocol", &self.protocol)
            .field("api_key", &self.api_key.as_ref().map(|_| "[redacted]"))
            .field("headers", &self.headers.as_ref().map(|_| "[redacted]"))
            .field("base_url", &self.base_url.as_ref().map(|_| "[configured]"))
            .field("models", &self.models)
            .field("enabled", &self.enabled)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
    Auto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub max_steps: u64,
    pub max_output_chars: u64,
    pub command_timeout_ms: u64,
    pub context_tokens: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_steps: 40,
            max_output_chars: 60_000,
            command_timeout_ms: 120_000,
            context_tokens: 128_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiConfig {
    pub theme: Theme,
    pub show_token_usage: bool,
}
impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            show_token_usage: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PermissionRules {
    #[serde(default)]
    pub allow: Vec<String>,
    #[serde(default)]
    pub deny: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodedConfig {
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    pub providers: IndexMap<String, ProviderConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modes: Option<Modes>,
    pub permissions: PermissionRules,
    pub limits: Limits,
    pub ui: UiConfig,
    pub sources: Vec<PathBuf>,
}

/// Snapshotting avoids mutating process environment during tests and keeps secrets out of Debug.
pub struct ConfigEnvironment {
    vars: HashMap<String, String>,
    pub home: PathBuf,
    pub cwd: PathBuf,
}
impl ConfigEnvironment {
    pub fn capture() -> Result<Self> {
        Ok(Self {
            vars: std::env::vars_os()
                .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
                .collect(),
            home: paths::process_home()?,
            cwd: std::env::current_dir().map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Config,
                    "Could not determine current directory.",
                    e,
                )
            })?,
        })
    }
    pub fn isolated(home: PathBuf, cwd: PathBuf) -> Self {
        Self {
            vars: HashMap::new(),
            home,
            cwd,
        }
    }
    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        self.vars.insert(key.into(), value.into());
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.vars.get(key).map(String::as_str)
    }
    pub fn config_dir(&self) -> PathBuf {
        self.get("CODED_HOME")
            .map(|s| paths::expand_home(s, &self.home))
            .unwrap_or_else(|| self.home.join(".coded"))
    }
}

pub fn defaults() -> Result<CodedConfig> {
    let providers = catalog::presets()?
        .into_iter()
        .map(|p| {
            (
                p.id,
                ProviderConfig {
                    protocol: Some(p.protocol),
                    api_key: p.env.map(|e| format!("env:{e}")),
                    base_url: p.base_url,
                    ..Default::default()
                },
            )
        })
        .collect();
    Ok(CodedConfig {
        model: DEFAULT_MODEL.into(),
        temperature: None,
        max_tokens: None,
        providers,
        modes: None,
        permissions: PermissionRules::default(),
        limits: Limits::default(),
        ui: UiConfig::default(),
        sources: vec![],
    })
}

/// Validate the same complete schema used during loading, while leaving the raw
/// document intact for settings persistence (including unknown user fields).
pub fn validate_layer(layer: &Value) -> Result<()> {
    merge_layer(defaults()?, layer).map(|_| ())
}

/// Zod strips unknown object fields before merging. Only recognized numeric
/// fields are normalized to JavaScript Number semantics; raw settings stay intact.
fn normalize_layer(layer: &Value) -> Result<Value> {
    fn fields(value: &Value, names: &[&str], path: &str) -> Result<Value> {
        let object = value.as_object().ok_or_else(|| {
            CodedError::config(format!("Invalid config: {path}: Expected object"))
        })?;
        Ok(Value::Object(
            object
                .iter()
                .filter(|(key, _)| names.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        ))
    }
    fn integer(value: &mut Value, path: &str) -> Result<()> {
        // JSON.parse uses binary64 even for integer literals. Rust's runtime
        // counters are bounded u64; actual output slicing uses the host usize.
        let number = value
            .as_f64()
            .filter(|n| {
                n.is_finite() && *n > 0.0 && n.fract() == 0.0 && *n < 18_446_744_073_709_551_616.0
            })
            .ok_or_else(|| {
                CodedError::config(format!(
                    "Invalid config: {path}: Expected positive integer representable as u64"
                ))
            })?;
        *value = Value::from(number as u64);
        Ok(())
    }
    let mut layer = fields(
        layer,
        &[
            "$schema",
            "model",
            "temperature",
            "maxTokens",
            "providers",
            "modes",
            "permissions",
            "limits",
            "ui",
        ],
        "(root)",
    )?;
    if let Some(value) = layer.get_mut("maxTokens") {
        integer(value, "maxTokens")?;
    }
    for (section, names) in [
        (
            "limits",
            &[
                "maxSteps",
                "maxOutputChars",
                "commandTimeoutMs",
                "contextTokens",
            ][..],
        ),
        ("ui", &["theme", "showTokenUsage"][..]),
        ("permissions", &["allow", "deny"][..]),
    ] {
        if let Some(value) = layer.get_mut(section) {
            *value = fields(value, names, section)?;
            if section == "limits"
                && let Some(object) = value.as_object_mut()
            {
                for (name, value) in object {
                    integer(value, &format!("limits.{name}"))?;
                }
            }
        }
    }
    for (section, names) in [
        (
            "providers",
            &[
                "type",
                "apiKey",
                "baseURL",
                "headers",
                "models",
                "contextWindow",
                "tools",
                "enabled",
            ][..],
        ),
        (
            "modes",
            &[
                "name",
                "description",
                "prompt",
                "tools",
                "permissions",
                "autoAllow",
            ][..],
        ),
    ] {
        if let Some(value) = layer.get_mut(section) {
            let records = value.as_object_mut().ok_or_else(|| {
                CodedError::config(format!("Invalid config: {section}: Expected object"))
            })?;
            for (id, value) in records {
                *value = fields(value, names, &format!("{section}.{id}"))?;
                if section == "providers" {
                    if let Some(number) = value.get_mut("contextWindow") {
                        integer(number, &format!("providers.{id}.contextWindow"))?;
                    }
                } else if let Some(permissions) = value.get_mut("permissions") {
                    *permissions = fields(
                        permissions,
                        &["read", "write", "shell", "network"],
                        &format!("modes.{id}.permissions"),
                    )?;
                }
            }
        }
    }
    Ok(layer)
}

/// Reject known nulls before serde so optional fields cannot silently disappear.
fn validate_normalized_layer(layer: &Value) -> Result<()> {
    let root = layer
        .as_object()
        .ok_or_else(|| CodedError::config("Invalid config: (root): Expected object"))?;
    fn reject_null(v: &Value, path: &str) -> Result<()> {
        if v.is_null() {
            return Err(CodedError::config(format!(
                "Invalid config: {path}: null is not allowed"
            )));
        }
        if let Some(o) = v.as_object() {
            for (k, v) in o {
                reject_null(v, &format!("{path}.{k}"))?;
            }
        }
        if let Some(a) = v.as_array() {
            for (i, v) in a.iter().enumerate() {
                reject_null(v, &format!("{path}.{i}"))?;
            }
        }
        Ok(())
    }
    for key in [
        "$schema",
        "model",
        "temperature",
        "maxTokens",
        "providers",
        "modes",
        "permissions",
        "limits",
        "ui",
    ] {
        if let Some(value) = root.get(key) {
            reject_null(value, key)?;
        }
    }
    for key in ["$schema", "model"] {
        if let Some(v) = root.get(key)
            && !v.is_string()
        {
            return Err(CodedError::config(format!(
                "Invalid config: {key}: Expected string"
            )));
        }
    }
    for key in ["providers", "modes", "permissions", "limits", "ui"] {
        if let Some(v) = root.get(key)
            && !v.is_object()
        {
            return Err(CodedError::config(format!(
                "Invalid config: {key}: Expected object"
            )));
        }
    }
    if let Some(v) = root.get("temperature")
        && !v.as_f64().is_some_and(|n| (0.0..=2.0).contains(&n))
    {
        return Err(CodedError::config(
            "Invalid config: temperature must be between 0 and 2",
        ));
    }
    fn positive(v: &Value, key: &str) -> Result<()> {
        if v.as_f64()
            .is_some_and(|n| n > 0.0 && n.fract() == 0.0 && n < 18_446_744_073_709_551_616.0)
        {
            Ok(())
        } else {
            Err(CodedError::config(format!(
                "Invalid config: {key}: Expected positive integer"
            )))
        }
    }
    if let Some(v) = root.get("maxTokens") {
        positive(v, "maxTokens")?;
    }
    if let Some(limits) = root.get("limits").and_then(Value::as_object) {
        for key in [
            "maxSteps",
            "maxOutputChars",
            "commandTimeoutMs",
            "contextTokens",
        ] {
            if let Some(v) = limits.get(key) {
                positive(v, key)?;
            }
        }
    }
    if let Some(providers) = root.get("providers").and_then(Value::as_object) {
        for (id, provider) in providers {
            let cfg: ProviderConfig = serde_json::from_value(provider.clone()).map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Config,
                    format!("Invalid provider config: {id}"),
                    e,
                )
            })?;
            if cfg.context_window == Some(0) {
                return Err(CodedError::config(format!(
                    "Invalid config: providers.{id}.contextWindow"
                )));
            }
        }
    }
    if let Some(modes) = root.get("modes").and_then(Value::as_object) {
        for (id, mode) in modes {
            let cfg: crate::types::ModeDefinition =
                serde_json::from_value(mode.clone()).map_err(|e| {
                    CodedError::caused_by(
                        ErrorCode::Config,
                        format!("Invalid mode config: {id}"),
                        e,
                    )
                })?;
            if matches!(cfg.tools,crate::types::ToolSelection::All(ref value) if value != "*") {
                return Err(CodedError::config(format!(
                    "Invalid config: modes.{id}.tools"
                )));
            }
        }
    }
    Ok(())
}

/// Merge only documented fields; unknown JSON keys stay out of the runtime config.
pub fn merge_layer(base: CodedConfig, layer: &Value) -> Result<CodedConfig> {
    let layer = normalize_layer(layer)?;
    validate_normalized_layer(&layer)?;
    let mut value = serde_json::to_value(base).map_err(|e| {
        CodedError::caused_by(ErrorCode::Config, "Could not merge configuration.", e)
    })?;
    let object = layer
        .as_object()
        .ok_or_else(|| CodedError::config("Invalid config object"))?;
    for key in ["model", "temperature", "maxTokens"] {
        if let Some(v) = object.get(key) {
            value[key] = v.clone();
        }
    }
    for key in ["limits", "ui", "permissions"] {
        if let Some(v) = object.get(key).and_then(Value::as_object) {
            for (name, item) in v {
                value[key][name] = item.clone();
            }
        }
    }
    if let Some(providers) = object.get("providers").and_then(Value::as_object) {
        for (id, cfg) in providers {
            if value["providers"].get(id).is_none() {
                value["providers"][id] = serde_json::json!({});
            }
            if let Some(fields) = cfg.as_object() {
                for (key, v) in fields {
                    value["providers"][id][key] = v.clone();
                }
            }
        }
    }
    if let Some(modes) = object.get("modes").and_then(Value::as_object) {
        if !value["modes"].is_object() {
            value["modes"] = serde_json::json!({});
        }
        for (id, mode) in modes {
            value["modes"][id] = mode.clone();
        }
    }
    serde_json::from_value(value).map_err(|e| {
        CodedError::caused_by(
            ErrorCode::Config,
            "Invalid configuration field or value.",
            e,
        )
    })
}

pub fn normalize_provider_type(protocol: Option<&str>, id: &str) -> String {
    let value = protocol.unwrap_or(id).trim().to_lowercase();
    if [
        "openai",
        "openrouter",
        "meta",
        "groq",
        "ollama",
        "lmstudio",
        "vllm",
        "deepseek",
        "together",
        "mistral",
        "xai",
        "perplexity",
        "fireworks",
        "cerebras",
        "cohere",
        "ai21",
        "sambanova",
        "nebius",
        "novita",
        "hyperbolic",
        "nvidia",
        "github",
        "moonshot",
        "zai",
        "dashscope",
    ]
    .contains(&value.as_str())
        || value.is_empty()
    {
        "openai".into()
    } else {
        value
    }
}

pub fn resolve_secret(value: Option<&str>, env: &ConfigEnvironment) -> Option<String> {
    let value = value.filter(|s| !s.is_empty())?;
    if let Some(name) = value
        .strip_prefix("env:")
        .or_else(|| value.strip_prefix('$'))
    {
        env.get(name).filter(|s| !s.is_empty()).map(str::to_owned)
    } else {
        Some(value.into())
    }
}

pub fn load(
    workspace: &Path,
    env: &ConfigEnvironment,
    overrides: Option<&Value>,
    skip_files: bool,
) -> Result<CodedConfig> {
    load_layers(Some(workspace), env, overrides, skip_files)
}

/// Load application settings before a workspace is chosen. Project files in the
/// launch directory must not affect global settings or block the welcome screen.
pub fn load_global(env: &ConfigEnvironment) -> Result<CodedConfig> {
    load_layers(None, env, None, false)
}

fn load_layers(
    workspace: Option<&Path>,
    env: &ConfigEnvironment,
    overrides: Option<&Value>,
    skip_files: bool,
) -> Result<CodedConfig> {
    let mut cfg = defaults()?;
    if !skip_files {
        let mut layers = vec![env.config_dir().join("config.json")];
        if let Some(workspace) = workspace {
            layers.push(paths::normalize_workspace(workspace, &env.cwd).join(".coded/config.json"));
        }
        if let Some(explicit) = env.get("CODED_CONFIG").filter(|s| !s.is_empty()) {
            layers.push(paths::normalize_workspace(
                &paths::expand_home(explicit, &env.home),
                &env.cwd,
            ));
        }
        for file in layers {
            let raw = match fs::read_to_string(&file) {
                Ok(s) => s,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => {
                    return Err(CodedError::caused_by(
                        ErrorCode::Config,
                        format!("Could not read config at {}", file.display()),
                        e,
                    ));
                }
            };
            let layer: Value = serde_json::from_str(&raw).map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Config,
                    format!("Invalid JSON in {}", file.display()),
                    e,
                )
            })?;
            cfg = merge_layer(cfg, &layer).map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Config,
                    format!("Invalid config in {}: {}", file.display(), e),
                    e,
                )
            })?;
            cfg.sources.push(file);
        }
    }
    if let Some(layer) = overrides {
        cfg = merge_layer(cfg, layer)?;
    }
    if let Some(model) = env.get("CODED_MODEL").filter(|s| !s.is_empty()) {
        cfg.model = model.into();
    }
    if let Some(theme) = env.get("CODED_THEME") {
        if theme == "light" {
            cfg.ui.theme = Theme::Light;
        } else if theme == "dark" {
            cfg.ui.theme = Theme::Dark;
        }
    }
    for (id, p) in &mut cfg.providers {
        p.api_key = resolve_secret(p.api_key.as_deref(), env);
        if let Some(name) = p.base_url.as_deref().and_then(|s| s.strip_prefix("env:")) {
            p.base_url = env
                .get(name)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .or_else(|| (id == "local").then(|| "http://127.0.0.1:11434/v1".into()));
        }
        let protocol = normalize_provider_type(p.protocol.as_deref(), id);
        if p.base_url.as_ref().is_none_or(|s| s.is_empty()) {
            p.base_url = match protocol.as_str() {
                "openai" => Some("https://api.openai.com/v1".into()),
                "anthropic" => Some("https://api.anthropic.com".into()),
                "google" => Some("https://generativelanguage.googleapis.com/v1beta".into()),
                _ => None,
            };
        }
        p.protocol = Some(protocol);
    }
    Ok(cfg)
}

/// Update the raw global document so unrelated/unknown user fields survive settings edits.
pub fn update_global(
    env: &ConfigEnvironment,
    update: impl FnOnce(&mut serde_json::Map<String, Value>) -> Result<()>,
) -> Result<PathBuf> {
    let path = env.config_dir().join("config.json");
    let mut value = match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str::<Value>(&raw).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Config,
                "Refusing to overwrite invalid global JSON.",
                e,
            )
        })?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(e) => {
            return Err(CodedError::caused_by(
                ErrorCode::Config,
                "Could not read global configuration.",
                e,
            ));
        }
    };
    let object = value
        .as_object_mut()
        .ok_or_else(|| CodedError::config("Global configuration must be an object."))?;
    update(object)?;
    validate_layer(&value)?;
    crate::session::atomic_json(&path, &value, true)?;
    Ok(path)
}

pub fn save_provider(env: &ConfigEnvironment, id: &str, setup: &ProviderConfig) -> Result<PathBuf> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(CodedError::config("Invalid provider id."));
    }
    update_global(env, |root| {
        let providers = root
            .entry("providers")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| CodedError::config("providers must be an object"))?;
        let target = providers
            .entry(id)
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| CodedError::config("provider must be an object"))?;
        let values = serde_json::to_value(setup)
            .map_err(|e| CodedError::caused_by(ErrorCode::Config, "Invalid provider setup", e))?;
        if let Some(fields) = values.as_object() {
            for (key, v) in fields {
                if v.as_str() != Some("") {
                    target.insert(key.clone(), v.clone());
                }
            }
        }
        if setup.enabled == Some(false) {
            target.remove("apiKey");
        }
        Ok(())
    })
}

pub fn save_theme(env: &ConfigEnvironment, theme: Theme) -> Result<PathBuf> {
    update_global(env, |root| {
        let ui = root
            .entry("ui")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| CodedError::config("ui must be an object"))?;
        ui.insert(
            "theme".into(),
            serde_json::to_value(theme)
                .map_err(|e| CodedError::caused_by(ErrorCode::Config, "Invalid theme", e))?,
        );
        Ok(())
    })
}
