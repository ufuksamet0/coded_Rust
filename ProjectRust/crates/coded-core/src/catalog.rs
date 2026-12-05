use crate::{CodedError, Result, config::ProviderConfig};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderModel {
    pub id: String,
    pub label: String,
    pub context_window: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommended: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub protocol: String,
    pub env: Option<String>,
    #[serde(rename = "baseURL")]
    pub base_url: Option<String>,
    pub console: Option<String>,
    pub default_model: Option<String>,
    pub models: Vec<ProviderModel>,
    #[serde(default)]
    pub local: bool,
}

pub fn presets() -> Result<Vec<ProviderPreset>> {
    serde_json::from_str(include_str!("../../../assets/providers.json")).map_err(|e| {
        CodedError::caused_by(
            crate::ErrorCode::Config,
            "Bundled provider catalog is invalid.",
            e,
        )
    })
}

pub fn parse_model_ref(input: &str) -> (String, String) {
    let s = input.trim();
    if let Some((p, m)) = s.split_once('/')
        && !p.is_empty()
    {
        return (p.into(), m.into());
    }
    let lower = s.to_lowercase();
    let provider = if lower.starts_with("claude") {
        "anthropic"
    } else if ["gpt", "o1", "o3", "o4"]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        "openai"
    } else if lower.starts_with("gemini") {
        "google"
    } else {
        "local"
    };
    (provider.into(), s.into())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    #[serde(flatten)]
    pub model: ProviderModel,
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local: Option<bool>,
}

pub fn is_local_endpoint(url: Option<&str>) -> bool {
    let s = url.unwrap_or("").to_ascii_lowercase();
    let s = s
        .strip_prefix("http://")
        .or_else(|| s.strip_prefix("https://"))
        .unwrap_or(&s);
    ["localhost", "127.0.0.1", "0.0.0.0", "[::1]"]
        .iter()
        .any(|host| {
            s.strip_prefix(host).is_some_and(|tail| {
                tail.is_empty() || tail.starts_with(':') || tail.starts_with('/')
            })
        })
}

pub fn is_connected(id: &str, config: &ProviderConfig, catalog: &[ProviderPreset]) -> bool {
    if config.enabled == Some(false) {
        return false;
    }
    if config.api_key.as_ref().is_some_and(|k| !k.is_empty()) {
        return true;
    }
    if config.enabled == Some(true) {
        return config.base_url.as_ref().is_some_and(|s| !s.is_empty());
    }
    catalog.iter().find(|p| p.id == id).is_some_and(|p| {
        p.local
            && config.base_url.as_ref().is_some_and(|s| !s.is_empty())
            && config.base_url != p.base_url
    })
}

pub fn list_models(
    providers: &IndexMap<String, ProviderConfig>,
    connected_only: bool,
) -> Result<Vec<ModelInfo>> {
    let catalog = presets()?;
    let mut all: Vec<ModelInfo> = catalog
        .iter()
        .flat_map(|p| {
            p.models.iter().cloned().map(move |model| ModelInfo {
                model,
                provider: p.id.clone(),
                local: p.local.then_some(true),
            })
        })
        .collect();
    for (id, config) in providers {
        for model in config.models.as_deref().unwrap_or(&[]) {
            if all
                .iter()
                .any(|m| &m.provider == id && &m.model.id == model)
            {
                continue;
            }
            all.push(ModelInfo {
                model: ProviderModel {
                    id: model.clone(),
                    label: model.clone(),
                    context_window: config.context_window.unwrap_or(128_000),
                    max_output: None,
                    recommended: None,
                },
                provider: id.clone(),
                local: None,
            });
        }
    }
    if connected_only {
        all.retain(|m| {
            providers
                .get(&m.provider)
                .is_some_and(|p| is_connected(&m.provider, p, &catalog))
        });
    }
    Ok(all)
}

pub fn context_window_for(
    provider: &str,
    model: &str,
    providers: &IndexMap<String, ProviderConfig>,
) -> Result<u64> {
    Ok(presets()?
        .iter()
        .find(|p| p.id == provider)
        .and_then(|p| p.models.iter().find(|m| m.id == model))
        .map(|m| m.context_window)
        .or_else(|| providers.get(provider).and_then(|p| p.context_window))
        .unwrap_or(128_000))
}
