use crate::{
    CodedError, ErrorCode, Result,
    catalog::{self, ModelInfo, ProviderModel},
    config::{CodedConfig, ProviderConfig},
    providers::trim_base_url,
};
use serde_json::Value;
use std::{
    collections::{HashMap, hash_map::RandomState},
    hash::BuildHasher,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

struct Cached {
    models: Vec<ModelInfo>,
    at: Instant,
}
/// Cache by endpoint, avoiding the original global cache leaking one server's
/// catalog into another configured server. Entries never include credentials.
pub struct ModelDiscovery {
    client: reqwest::Client,
    cache: Mutex<HashMap<(String, u64), Cached>>,
    fingerprints: RandomState,
    ttl: Duration,
}
impl ModelDiscovery {
    pub fn new() -> Result<Self> {
        Self::with_ttl(Duration::from_secs(3600))
    }
    pub fn with_ttl(ttl: Duration) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Network,
                    "Could not initialize model discovery client.",
                    e,
                )
            })?;
        Ok(Self {
            client,
            cache: Mutex::new(HashMap::new()),
            fingerprints: RandomState::new(),
            ttl,
        })
    }
    pub async fn clear(&self) {
        self.cache.lock().await.clear();
    }
    pub async fn fetch_openrouter(
        &self,
        config: &ProviderConfig,
        force_refresh: bool,
        cancel: &CancellationToken,
    ) -> Result<Vec<ModelInfo>> {
        if cancel.is_cancelled() {
            return Err(CodedError::new(
                ErrorCode::Aborted,
                "Model discovery aborted.",
            ));
        }
        let endpoint = trim_base_url(
            config
                .base_url
                .as_deref()
                .unwrap_or("https://openrouter.ai/api/v1"),
        );
        // Scope cached results to endpoint and authentication without retaining
        // a second plaintext key in the cache. The fingerprint is process-local.
        let key = (
            endpoint.clone(),
            self.fingerprints.hash_one(&config.api_key),
        );
        let stale = {
            let cache = self.cache.lock().await;
            if let Some(cached) = cache.get(&key) {
                if !force_refresh && cached.at.elapsed() < self.ttl {
                    return Ok(cached.models.clone());
                }
                Some(cached.models.clone())
            } else {
                None
            }
        };
        let mut request = self
            .client
            .get(format!("{endpoint}/models"))
            .header("content-type", "application/json");
        if let Some(key) = config.api_key.as_ref().filter(|key| !key.is_empty()) {
            request = request.bearer_auth(key);
        }
        let result = async {
            let response = request.send().await.map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Network,
                    "OpenRouter model listesi alınamadı: connection failed.",
                    e.without_url(),
                )
            })?;
            if !response.status().is_success() {
                return Err(CodedError::new(
                    ErrorCode::Network,
                    format!(
                        "OpenRouter model listesi alınamadı: HTTP {}.",
                        response.status().as_u16()
                    ),
                ));
            }
            use futures_util::StreamExt;
            let mut stream = response.bytes_stream();
            let mut bytes = Vec::new();
            while let Some(chunk) = stream.next().await {
                let chunk = chunk.map_err(|e| {
                    CodedError::caused_by(
                        ErrorCode::Network,
                        "OpenRouter model listesi alınamadı: response failed.",
                        e.without_url(),
                    )
                })?;
                if bytes.len() + chunk.len() > 16 * 1024 * 1024 {
                    return Err(CodedError::new(
                        ErrorCode::Network,
                        "OpenRouter catalog exceeds the safety limit.",
                    ));
                }
                bytes.extend_from_slice(&chunk);
            }
            let value: Value = serde_json::from_slice(&bytes).map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Network,
                    "OpenRouter model listesi alınamadı: invalid JSON.",
                    e,
                )
            })?;
            let data = value["data"].as_array().ok_or_else(|| {
                CodedError::new(
                    ErrorCode::Network,
                    "OpenRouter model listesi alınamadı: invalid catalog.",
                )
            })?;
            let mut models = Vec::new();
            for model in data {
                let id = model["id"]
                    .as_str()
                    .ok_or_else(|| {
                        CodedError::new(
                            ErrorCode::Network,
                            "OpenRouter catalog contains an invalid model ID.",
                        )
                    })?
                    .to_owned();
                let lower = id.to_lowercase();
                let recommended = [
                    "coder", "code", "coding", "instruct", "chat", "sonnet", "opus", "gpt-4",
                    "gpt-5",
                ]
                .iter()
                .any(|key| lower.contains(key));
                models.push(ModelInfo {
                    model: ProviderModel {
                        id: id.clone(),
                        label: model["name"].as_str().unwrap_or(&id).into(),
                        context_window: model
                            .pointer("/top_provider/context_length")
                            .and_then(Value::as_u64)
                            .or_else(|| model["context_length"].as_u64())
                            .unwrap_or(128_000),
                        max_output: model
                            .pointer("/top_provider/max_completion_tokens")
                            .and_then(Value::as_u64),
                        recommended: Some(recommended),
                    },
                    provider: "openrouter".into(),
                    local: None,
                });
            }
            Ok(models)
        };
        let result = tokio::select! {_=cancel.cancelled()=>return Err(CodedError::new(ErrorCode::Aborted,"Model discovery aborted.")),result=result=>result};
        match result {
            Ok(models) => {
                let mut cache = self.cache.lock().await;
                if cache.len() >= 16
                    && !cache.contains_key(&key)
                    && let Some(oldest) = cache
                        .iter()
                        .min_by_key(|(_, c)| c.at)
                        .map(|(k, _)| k.clone())
                {
                    cache.remove(&oldest);
                }
                cache.insert(
                    key,
                    Cached {
                        models: models.clone(),
                        at: Instant::now(),
                    },
                );
                Ok(models)
            }
            Err(error) => stale.ok_or(error),
        }
    }
    pub async fn list(
        &self,
        config: &CodedConfig,
        connected_only: bool,
        cancel: &CancellationToken,
    ) -> Result<Vec<ModelInfo>> {
        if cancel.is_cancelled() {
            return Err(CodedError::new(
                ErrorCode::Aborted,
                "Model discovery aborted.",
            ));
        }
        let mut base = catalog::list_models(&config.providers, connected_only)?;
        let presets = catalog::presets()?;
        if let Some(provider) = config.providers.get("openrouter")
            && catalog::is_connected("openrouter", provider, &presets)
        {
            match self.fetch_openrouter(provider, false, cancel).await {
                Ok(models) => {
                    let known = base
                        .iter()
                        .filter(|m| m.provider == "openrouter")
                        .map(|m| m.model.id.clone())
                        .collect::<std::collections::HashSet<_>>();
                    // The original filters against the static/configured base,
                    // then preserves the API's ordering (including duplicates).
                    base.extend(models.into_iter().filter(|m| !known.contains(&m.model.id)));
                }
                Err(error) if error.code == ErrorCode::Aborted => return Err(error),
                Err(_) => {}
            }
        }
        Ok(base)
    }
}
