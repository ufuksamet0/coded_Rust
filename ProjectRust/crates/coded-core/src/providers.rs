use crate::{
    CodedError, ErrorCode, Result, catalog,
    config::{CodedConfig, ProviderConfig},
    sse::{SseDecoder, SseEvent},
    types::{ChatMessage, ProviderEvent, ToolCall, Usage},
};
use futures_util::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    pin::Pin,
    time::Duration,
};
use tokio_util::sync::CancellationToken;

pub type ProviderStream<'a> = Pin<Box<dyn Stream<Item = Result<ProviderEvent>> + Send + 'a>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub read_only: bool,
    pub category: crate::types::PermissionCategory,
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub model: String,
    pub system: String,
    pub messages: Vec<ChatMessage>,
    pub tools: Vec<ToolSpec>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u64>,
    pub cancel: CancellationToken,
}

pub trait Provider: Send + Sync {
    fn id(&self) -> &str;
    fn stream(&self, request: ChatRequest) -> ProviderStream<'_>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    OpenAi,
    Anthropic,
    Google,
}

pub struct HttpProvider {
    id: String,
    name: String,
    protocol: Protocol,
    config: ProviderConfig,
    client: reqwest::Client,
    base_url: String,
}

pub fn trim_base_url(base: &str) -> String {
    let trimmed = base.trim_end_matches('/');
    if let Ok(url) = reqwest::Url::parse(trimmed) {
        let local = url
            .host_str()
            .is_some_and(|h| ["localhost", "127.0.0.1", "[::1]", "::1"].contains(&h));
        if local && url.path() == "/" && !trimmed.ends_with('/') && url.query().is_none() {
            return format!("{trimmed}/v1");
        }
    }
    trimmed.into()
}

impl HttpProvider {
    pub fn new(id: &str, config: &ProviderConfig) -> Result<Self> {
        if config.enabled == Some(false) {
            return Err(CodedError::config(format!(
                "Provider \"{id}\" is disabled."
            )));
        }
        let protocol = match config.protocol.as_deref().unwrap_or(match id {
            "anthropic" => "anthropic",
            "google" => "google",
            _ => "openai",
        }) {
            "openai" => Protocol::OpenAi,
            "anthropic" => Protocol::Anthropic,
            "google" => Protocol::Google,
            other => {
                return Err(CodedError::config(format!(
                    "Unsupported provider type \"{other}\" for \"{id}\"."
                )));
            }
        };
        let catalog = catalog::presets()?;
        let preset = catalog.iter().find(|p| p.id == id);
        let fallback = match protocol {
            Protocol::OpenAi => "https://api.openai.com/v1",
            Protocol::Anthropic => "https://api.anthropic.com",
            Protocol::Google => "https://generativelanguage.googleapis.com/v1beta",
        };
        let base_url = trim_base_url(
            config
                .base_url
                .as_deref()
                .or_else(|| preset.and_then(|p| p.base_url.as_deref()))
                .unwrap_or(fallback),
        );
        let local = catalog::is_local_endpoint(Some(&base_url)) || preset.is_some_and(|p| p.local);
        if config.api_key.as_ref().is_none_or(|s| s.is_empty())
            && (protocol != Protocol::OpenAi || !local)
        {
            let hint = preset
                .and_then(|p| p.env.as_deref())
                .unwrap_or("OPENAI_API_KEY");
            return Err(CodedError::new(
                ErrorCode::Auth,
                format!(
                    "No API key configured for \"{id}\". Set {hint} or add providers.{id}.apiKey to ~/.coded/config.json."
                ),
            ));
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(600))
            .connect_timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| {
                CodedError::caused_by(ErrorCode::Network, "Could not initialize HTTP client.", e)
            })?;
        let name = match protocol {
            Protocol::Anthropic => "Anthropic",
            Protocol::Google => "Google",
            Protocol::OpenAi if id == "openai" => "OpenAI",
            _ => id,
        }
        .into();
        Ok(Self {
            id: id.into(),
            name,
            protocol,
            config: config.clone(),
            client,
            base_url,
        })
    }

    pub fn resolve(config: &CodedConfig, reference: &str) -> Result<(Self, String, u64)> {
        let (id, model) = catalog::parse_model_ref(reference);
        let cfg=config.providers.get(&id).ok_or_else(||CodedError::config(format!("Provider \"{id}\" is not configured. Add it under \"providers\" in ~/.coded/config.json. Known providers: {}.",config.providers.keys().cloned().collect::<Vec<_>>().join(", "))))?;
        let window = catalog::context_window_for(&id, &model, &config.providers)?;
        Ok((Self::new(&id, cfg)?, model, window))
    }

    pub fn request_body(&self, request: &ChatRequest) -> Result<Value> {
        let mut body = match self.protocol {
            Protocol::OpenAi => {
                json!({"model":request.model,"messages":openai_messages(&request.system,&request.messages),"stream":true})
            }
            Protocol::Anthropic => {
                let max_output = catalog::presets()?
                    .iter()
                    .find(|p| p.id == self.id)
                    .and_then(|p| p.models.iter().find(|m| m.id == request.model))
                    .and_then(|m| m.max_output);
                json!({"model":request.model,"max_tokens":request.max_tokens.or(max_output).unwrap_or(8192),"system":request.system,"messages":anthropic_messages(&request.messages),"stream":true})
            }
            Protocol::Google => {
                json!({"contents":google_contents(&request.messages),"generationConfig":{}})
            }
        };
        match self.protocol {
            Protocol::OpenAi => {
                let lower = request.model.to_ascii_lowercase();
                let reasoning = ["gpt-5", "o1", "o3", "o4"]
                    .iter()
                    .any(|p| lower.starts_with(p));
                if !reasoning && let Some(temp) = request.temperature {
                    body["temperature"] = json!(temp);
                }
                if let Some(max) = request.max_tokens {
                    body[if reasoning {
                        "max_completion_tokens"
                    } else {
                        "max_tokens"
                    }] = json!(max);
                }
                if self.config.tools != Some(false) && !request.tools.is_empty() {
                    body["tools"]=json!(request.tools.iter().map(|t|json!({"type":"function","function":{"name":t.name,"description":t.description,"parameters":t.parameters}})).collect::<Vec<_>>());
                    body["tool_choice"] = json!("auto");
                }
                if self.id == "openrouter"
                    || self.base_url.contains("api.openai.com")
                    || self.base_url.contains("openrouter.ai")
                {
                    body["stream_options"] = json!({"include_usage":true});
                }
            }
            Protocol::Anthropic => {
                if let Some(temp) = request.temperature {
                    body["temperature"] = json!(temp);
                }
                if !request.tools.is_empty() {
                    body["tools"]=json!(request.tools.iter().map(|t|json!({"name":t.name,"description":t.description,"input_schema":t.parameters})).collect::<Vec<_>>());
                }
            }
            Protocol::Google => {
                if !request.system.trim().is_empty() {
                    body["systemInstruction"] = json!({"parts":[{"text":request.system}]});
                }
                if let Some(temp) = request.temperature {
                    body["generationConfig"]["temperature"] = json!(temp);
                }
                if let Some(max) = request.max_tokens {
                    body["generationConfig"]["maxOutputTokens"] = json!(max);
                }
                if !request.tools.is_empty() {
                    body["tools"] = json!([{"functionDeclarations":request.tools.iter().map(|t|json!({"name":t.name,"description":t.description,"parameters":sanitize_schema(&t.parameters)})).collect::<Vec<_>>()}]);
                }
            }
        }
        Ok(body)
    }

    async fn send(&self, request: &ChatRequest, body: Value) -> Result<reqwest::Response> {
        let url = match self.protocol {
            Protocol::OpenAi => format!("{}/chat/completions", self.base_url),
            Protocol::Anthropic => format!("{}/v1/messages", self.base_url),
            Protocol::Google => {
                // Use a single encoded path segment; model vendor slashes must not change the route.
                let encoded: String = request
                    .model
                    .bytes()
                    .map(|b| {
                        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                            (b as char).to_string()
                        } else {
                            format!("%{b:02X}")
                        }
                    })
                    .collect();
                format!(
                    "{}/models/{encoded}:streamGenerateContent?alt=sse",
                    self.base_url
                )
            }
        };
        let mut builder = self
            .client
            .post(url)
            .header("content-type", "application/json");
        // Header precedence matches the original adapters.
        if self.protocol == Protocol::Anthropic {
            builder = builder.header("anthropic-version", "2023-06-01");
        }
        if self.protocol != Protocol::OpenAi
            && let Some(key) = &self.config.api_key
        {
            builder = builder.header(
                if self.protocol == Protocol::Anthropic {
                    "x-api-key"
                } else {
                    "x-goog-api-key"
                },
                key,
            );
        }
        if let Some(headers) = &self.config.headers {
            for (key, value) in headers {
                builder = builder.header(key, value);
            }
        }
        if self.protocol == Protocol::OpenAi
            && let Some(key) = &self.config.api_key
        {
            builder = builder.bearer_auth(key);
        }
        let response = tokio::select! {
            _=request.cancel.cancelled()=>return Err(aborted()),
            response=builder.json(&body).send()=>response.map_err(|e|CodedError::caused_by(ErrorCode::Network,format!("Could not reach {}.",self.name),e.without_url()))?,
        };
        if response.status().is_success() {
            return Ok(response);
        }
        let status = response.status().as_u16();
        let mut bytes = Vec::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = tokio::select! {_=request.cancel.cancelled()=>return Err(aborted()),next=stream.next()=>next}
        {
            let chunk = chunk.map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Network,
                    "Could not read provider error.",
                    e.without_url(),
                )
            })?;
            let remaining = 8192usize.saturating_sub(bytes.len());
            bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
            if bytes.len() >= 8192 {
                break;
            }
        }
        let raw = String::from_utf8_lossy(&bytes);
        let parsed = serde_json::from_str::<Value>(&raw).ok();
        let detail = parsed
            .as_ref()
            .and_then(|v| {
                v.pointer("/error/message")
                    .or_else(|| v.get("error"))
                    .or_else(|| v.get("message"))
            })
            .and_then(Value::as_str)
            .unwrap_or(&raw)
            .chars()
            .take(500)
            .collect::<String>();
        let detail = self.redact(&detail);
        let (code, message) = match status {
            401 | 403 => (
                ErrorCode::Auth,
                format!("{} rejected the API key ({status}). {detail}", self.name),
            ),
            429 => (
                ErrorCode::RateLimit,
                format!("{} rate limit reached (429). {detail}", self.name),
            ),
            500..=599 => (
                ErrorCode::Provider,
                format!("{} server error ({status}). {detail}", self.name),
            ),
            _ => (
                ErrorCode::Provider,
                format!("{} request failed ({status}). {detail}", self.name),
            ),
        };
        Err(CodedError::new(code, message.trim()))
    }
    fn redact(&self, text: &str) -> String {
        let mut text = text.to_owned();
        if let Some(key) = self.config.api_key.as_ref().filter(|s| !s.is_empty()) {
            text = text.replace(key, "[redacted]");
        }
        if let Some(headers) = &self.config.headers {
            for value in headers.values().filter(|s| !s.is_empty()) {
                text = text.replace(value, "[redacted]");
            }
        }
        text
    }
}

fn aborted() -> CodedError {
    CodedError::new(ErrorCode::Aborted, "Request aborted.")
}

impl Provider for HttpProvider {
    fn id(&self) -> &str {
        &self.id
    }
    fn stream(&self, request: ChatRequest) -> ProviderStream<'_> {
        Box::pin(async_stream::try_stream! {
            let body=self.request_body(&request)?;
            let response=self.send(&request,body).await?;
            let mut bytes=response.bytes_stream();let mut decoder=SseDecoder::default();let mut parser=StreamParser::new(self.protocol);
            let mut done=false;
            while !done {
                let chunk=tokio::select! {_=request.cancel.cancelled()=>Err(aborted()),next=bytes.next()=>Ok(next)}?;
                let Some(chunk)=chunk else {break;};
                let chunk=chunk.map_err(|e|CodedError::caused_by(ErrorCode::Network,format!("Stream error from {}.",self.name),e.without_url()))?;
                for event in decoder.push(&chunk)? {
                    if event.data=="[DONE]" {done=true;break;}
                    for event in parser.parse(event).map_err(|e|CodedError::new(e.code,self.redact(&e.message)))? {yield event;}
                }
            }
            if !done && let Some(event)=decoder.finish() && event.data!="[DONE]" {
                for event in parser.parse(event).map_err(|e|CodedError::new(e.code,self.redact(&e.message)))? {yield event;}
            }
            for event in parser.finish(&request) {yield event;}
        })
    }
}

fn parse_arguments(raw: &str) -> serde_json::Map<String, Value> {
    if raw.trim().is_empty() {
        return Default::default();
    }
    match serde_json::from_str::<Value>(raw) {
        Ok(Value::Object(map)) => map,
        Ok(value) => serde_json::Map::from_iter([("value".into(), value)]),
        Err(_) => serde_json::Map::from_iter([("__parse_error".into(), json!(raw))]),
    }
}

#[derive(Default)]
struct PendingCall {
    id: String,
    name: String,
    arguments: String,
}
struct StreamParser {
    protocol: Protocol,
    pending: BTreeMap<u64, PendingCall>,
    stop: String,
    saw_usage: bool,
    text_chars: usize,
    call_counter: u64,
}
impl StreamParser {
    fn new(protocol: Protocol) -> Self {
        Self {
            protocol,
            pending: BTreeMap::new(),
            stop: match protocol {
                Protocol::OpenAi => "stop",
                Protocol::Anthropic => "end_turn",
                Protocol::Google => "STOP",
            }
            .into(),
            saw_usage: false,
            text_chars: 0,
            call_counter: 0,
        }
    }
    fn parse(&mut self, event: SseEvent) -> Result<Vec<ProviderEvent>> {
        let Ok(chunk) = serde_json::from_str::<Value>(&event.data) else {
            return Ok(vec![]);
        };
        if let Some(error) = chunk.pointer("/error/message").and_then(Value::as_str) {
            return Err(CodedError::new(ErrorCode::Provider, error));
        }
        let mut out = vec![];
        match self.protocol {
            Protocol::OpenAi => {
                if let Some(usage) = chunk.get("usage").filter(|v| !v.is_null()) {
                    self.saw_usage = true;
                    out.push(ProviderEvent::Usage {
                        usage: Usage {
                            input_tokens: usage["prompt_tokens"].as_u64(),
                            output_tokens: usage["completion_tokens"].as_u64(),
                        },
                    });
                }
                for choice in chunk["choices"].as_array().into_iter().flatten() {
                    let delta = &choice["delta"];
                    if let Some(text) = delta["content"].as_str().filter(|s| !s.is_empty()) {
                        self.text_chars += text.encode_utf16().count();
                        out.push(ProviderEvent::Text { delta: text.into() });
                    }
                    for call in delta["tool_calls"].as_array().into_iter().flatten() {
                        let entry = self
                            .pending
                            .entry(call["index"].as_u64().unwrap_or(0))
                            .or_default();
                        if let Some(id) = call["id"].as_str().filter(|s| !s.is_empty()) {
                            entry.id = id.into();
                        }
                        if let Some(name) =
                            call["function"]["name"].as_str().filter(|s| !s.is_empty())
                        {
                            entry.name = name.into();
                        }
                        if let Some(args) = call["function"]["arguments"].as_str() {
                            entry.arguments.push_str(args);
                        }
                        if entry.arguments.len() > 4 * 1024 * 1024 {
                            return Err(CodedError::new(
                                ErrorCode::Provider,
                                "Tool arguments exceed safety limit.",
                            ));
                        }
                    }
                    if let Some(reason) = choice["finish_reason"].as_str() {
                        self.stop = reason.into();
                    }
                }
            }
            Protocol::Anthropic => match chunk["type"].as_str().unwrap_or("") {
                "message_start" => {
                    if let Some(n) = chunk["message"]["usage"]["input_tokens"]
                        .as_u64()
                        .filter(|n| *n > 0)
                    {
                        out.push(ProviderEvent::Usage {
                            usage: Usage {
                                input_tokens: Some(n),
                                output_tokens: None,
                            },
                        });
                    }
                }
                "content_block_start" => {
                    if let Some(index) = chunk["index"].as_u64()
                        && chunk["content_block"]["type"] == "tool_use"
                    {
                        self.pending.insert(
                            index,
                            PendingCall {
                                id: chunk["content_block"]["id"]
                                    .as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| format!("toolu_{index}")),
                                name: chunk["content_block"]["name"].as_str().unwrap_or("").into(),
                                arguments: String::new(),
                            },
                        );
                    }
                }
                "content_block_delta" => {
                    if chunk["delta"]["type"] == "text_delta" {
                        if let Some(text) =
                            chunk["delta"]["text"].as_str().filter(|s| !s.is_empty())
                        {
                            out.push(ProviderEvent::Text { delta: text.into() });
                        }
                    } else if chunk["delta"]["type"] == "input_json_delta"
                        && let Some(index) = chunk["index"].as_u64()
                        && let Some(entry) = self.pending.get_mut(&index)
                    {
                        entry
                            .arguments
                            .push_str(chunk["delta"]["partial_json"].as_str().unwrap_or(""));
                        if entry.arguments.len() > 4 * 1024 * 1024 {
                            return Err(CodedError::new(
                                ErrorCode::Provider,
                                "Tool arguments exceed safety limit.",
                            ));
                        }
                    }
                }
                "content_block_stop" => {
                    if let Some(index) = chunk["index"].as_u64()
                        && let Some(call) = self.pending.remove(&index)
                        && !call.name.is_empty()
                    {
                        out.push(ProviderEvent::ToolCall {
                            call: ToolCall {
                                id: call.id,
                                name: call.name,
                                input: parse_arguments(&call.arguments),
                            },
                        });
                    }
                }
                "message_delta" => {
                    if let Some(reason) = chunk["delta"]["stop_reason"].as_str() {
                        self.stop = reason.into();
                    }
                    if let Some(n) = chunk["usage"]["output_tokens"].as_u64().filter(|n| *n > 0) {
                        out.push(ProviderEvent::Usage {
                            usage: Usage {
                                input_tokens: None,
                                output_tokens: Some(n),
                            },
                        });
                    }
                }
                "error" => {
                    return Err(CodedError::new(
                        ErrorCode::Provider,
                        "Anthropic: stream error",
                    ));
                }
                _ => {}
            },
            Protocol::Google => {
                if let Some(reason) = chunk["promptFeedback"]["blockReason"].as_str() {
                    return Err(CodedError::new(
                        ErrorCode::Provider,
                        format!("Google blocked the prompt: {reason}"),
                    ));
                }
                if let Some(usage) = chunk.get("usageMetadata").filter(|v| !v.is_null()) {
                    out.push(ProviderEvent::Usage {
                        usage: Usage {
                            input_tokens: usage["promptTokenCount"].as_u64(),
                            output_tokens: usage["candidatesTokenCount"].as_u64(),
                        },
                    });
                }
                for candidate in chunk["candidates"].as_array().into_iter().flatten() {
                    if let Some(reason) = candidate["finishReason"].as_str() {
                        self.stop = reason.into();
                    }
                    for part in candidate["content"]["parts"]
                        .as_array()
                        .into_iter()
                        .flatten()
                    {
                        if let Some(text) = part["text"].as_str().filter(|s| !s.is_empty()) {
                            out.push(ProviderEvent::Text { delta: text.into() });
                        } else if let Some(call) = part.get("functionCall") {
                            self.call_counter += 1;
                            out.push(ProviderEvent::ToolCall {
                                call: ToolCall {
                                    id: format!(
                                        "gemini_{}_{}",
                                        chrono::Utc::now().timestamp_millis(),
                                        self.call_counter
                                    ),
                                    name: call["name"].as_str().unwrap_or("").into(),
                                    input: call["args"].as_object().cloned().unwrap_or_default(),
                                },
                            });
                        }
                    }
                }
            }
        }
        if self.pending.len() > 1024 {
            return Err(CodedError::new(
                ErrorCode::Provider,
                "Too many pending tool calls.",
            ));
        }
        Ok(out)
    }
    fn finish(&mut self, request: &ChatRequest) -> Vec<ProviderEvent> {
        let mut out = vec![];
        if self.protocol == Protocol::OpenAi {
            let has_tools = !self.pending.is_empty();
            for (index, call) in std::mem::take(&mut self.pending) {
                if call.name.is_empty() {
                    continue;
                }
                out.push(ProviderEvent::ToolCall {
                    call: ToolCall {
                        id: if call.id.is_empty() {
                            format!("call_{}_{index}", chrono::Utc::now().timestamp_millis())
                        } else {
                            call.id
                        },
                        name: call.name,
                        input: parse_arguments(&call.arguments),
                    },
                });
            }
            if !self.saw_usage && self.text_chars > 0 {
                let input_chars = request.system.encode_utf16().count()
                    + request
                        .messages
                        .iter()
                        .map(|m| m.content().encode_utf16().count())
                        .sum::<usize>();
                out.push(ProviderEvent::Usage {
                    usage: Usage {
                        input_tokens: Some(input_chars.div_ceil(4) as u64),
                        output_tokens: Some(self.text_chars.div_ceil(4) as u64),
                    },
                });
            }
            if has_tools {
                self.stop = "tool_calls".into();
            }
        }
        out.push(ProviderEvent::Done {
            stop_reason: self.stop.clone(),
        });
        out
    }
}

fn openai_messages(system: &str, messages: &[ChatMessage]) -> Vec<Value> {
    let mut out = vec![json!({"role":"system","content":system})];
    for message in messages {
        out.push(match message {
        ChatMessage::User{content}=>json!({"role":"user","content":content}),
        ChatMessage::Assistant{content,tool_calls}=> {
            let mut m=json!({"role":"assistant","content":if content.is_empty(){Value::Null}else{json!(content)}});
            if let Some(calls)=tool_calls.as_ref().filter(|c|!c.is_empty()) {m["tool_calls"]=json!(calls.iter().map(|c|json!({"id":c.id,"type":"function","function":{"name":c.name,"arguments":Value::Object(c.input.clone()).to_string()}})).collect::<Vec<_>>());}m
        },
        ChatMessage::Tool{result}=>json!({"role":"tool","tool_call_id":result.tool_call_id,"content":result.content}),
    });
    }
    out
}

fn anthropic_messages(messages: &[ChatMessage]) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    let mut known = HashSet::new();
    for message in messages {
        match message {
            ChatMessage::User { content } => {
                if !content.trim().is_empty() {
                    out.push(json!({"role":"user","content":[{"type":"text","text":content}]}));
                }
            }
            ChatMessage::Assistant {
                content,
                tool_calls,
            } => {
                let mut blocks = vec![];
                if !content.trim().is_empty() {
                    blocks.push(json!({"type":"text","text":content}));
                }
                for call in tool_calls.iter().flatten() {
                    known.insert(&call.id);
                    blocks.push(
                        json!({"type":"tool_use","id":call.id,"name":call.name,"input":call.input}),
                    );
                }
                if !blocks.is_empty() {
                    out.push(json!({"role":"assistant","content":blocks}));
                }
            }
            ChatMessage::Tool { result } => {
                if !known.contains(&result.tool_call_id) {
                    continue;
                }
                let mut block = json!({"type":"tool_result","tool_use_id":result.tool_call_id,"content":result.content});
                if result.is_error == Some(true) {
                    block["is_error"] = json!(true);
                }
                if let Some(last) = out.last_mut().filter(|m| m["role"] == "user") {
                    if let Some(items) = last["content"].as_array_mut() {
                        items.push(block);
                    }
                } else {
                    out.push(json!({"role":"user","content":[block]}));
                }
            }
        }
    }
    let start = out
        .iter()
        .position(|m| m["role"] == "user")
        .unwrap_or(out.len());
    out.drain(..start);
    out
}

fn google_contents(messages: &[ChatMessage]) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    for message in messages {
        match message {
            ChatMessage::User { content } => {
                if !content.trim().is_empty() {
                    out.push(json!({"role":"user","parts":[{"text":content}]}));
                }
            }
            ChatMessage::Assistant {
                content,
                tool_calls,
            } => {
                let mut parts = vec![];
                if !content.trim().is_empty() {
                    parts.push(json!({"text":content}));
                }
                for call in tool_calls.iter().flatten() {
                    parts.push(json!({"functionCall":{"name":call.name,"args":call.input}}));
                }
                if !parts.is_empty() {
                    out.push(json!({"role":"model","parts":parts}));
                }
            }
            ChatMessage::Tool { result } => {
                let part = json!({"functionResponse":{"name":result.name,"response":if result.is_error==Some(true){json!({"error":result.content})}else{json!({"result":result.content})}}});
                if let Some(last) = out.last_mut().filter(|m| m["role"] == "user") {
                    if let Some(items) = last["parts"].as_array_mut() {
                        items.push(part);
                    }
                } else {
                    out.push(json!({"role":"user","parts":[part]}));
                }
            }
        }
    }
    out
}

fn sanitize_schema(schema: &Value) -> Value {
    let mut clean = serde_json::Map::new();
    if let Some(object) = schema.as_object() {
        for (key, value) in object {
            if ![
                "type",
                "format",
                "description",
                "nullable",
                "enum",
                "items",
                "properties",
                "required",
                "minimum",
                "maximum",
                "minItems",
                "maxItems",
                "minLength",
                "maxLength",
                "pattern",
            ]
            .contains(&key.as_str())
            {
                continue;
            }
            let value = if key == "properties" {
                value
                    .as_object()
                    .map(|p| {
                        Value::Object(
                            p.iter()
                                .filter(|(_, v)| v.is_object())
                                .map(|(k, v)| (k.clone(), sanitize_schema(v)))
                                .collect(),
                        )
                    })
                    .unwrap_or_else(|| value.clone())
            } else if key == "items" && value.is_object() {
                sanitize_schema(value)
            } else {
                value.clone()
            };
            clean.insert(key.clone(), value);
        }
    }
    Value::Object(clean)
}
