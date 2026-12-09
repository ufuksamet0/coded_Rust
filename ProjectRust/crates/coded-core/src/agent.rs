use crate::{
    CodedError, ErrorCode, Result,
    config::CodedConfig,
    permissions::{Authorization, PermissionEngine},
    prompt,
    providers::{ChatRequest, Provider},
    text,
    tools::ToolRegistry,
    types::{
        ChatMessage, ModeDefinition, PermissionAnswer, PermissionRequest, ProviderEvent, ToolCall,
        ToolResult, Usage,
    },
};
use futures_util::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    borrow::Cow,
    collections::HashSet,
    future::Future,
    path::PathBuf,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentFailure {
    pub code: ErrorCode,
    pub message: String,
}
impl From<CodedError> for AgentFailure {
    fn from(error: CodedError) -> Self {
        Self {
            code: error.code,
            message: error.message,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum AgentEvent {
    TurnStart,
    AssistantStart,
    Text { delta: String },
    AssistantEnd { message: ChatMessage },
    ToolStart { call: ToolCall },
    ToolEnd { call: ToolCall, result: ToolResult },
    TurnEnd { usage: Usage },
    Error { error: AgentFailure },
}

pub trait Approval: Send + Sync {
    fn confirm(
        &self,
        request: PermissionRequest,
    ) -> Pin<Box<dyn Future<Output = PermissionAnswer> + Send + '_>>;
}
pub struct PendingPermission {
    pub request: PermissionRequest,
    pub answer: oneshot::Sender<PermissionAnswer>,
}
pub struct ChannelApproval {
    sender: mpsc::Sender<PendingPermission>,
}
impl ChannelApproval {
    pub fn new(sender: mpsc::Sender<PendingPermission>) -> Self {
        Self { sender }
    }
}
impl Approval for ChannelApproval {
    fn confirm(
        &self,
        request: PermissionRequest,
    ) -> Pin<Box<dyn Future<Output = PermissionAnswer> + Send + '_>> {
        Box::pin(async move {
            let (tx, rx) = oneshot::channel();
            if self
                .sender
                .send(PendingPermission {
                    request,
                    answer: tx,
                })
                .await
                .is_err()
            {
                return PermissionAnswer::Deny;
            }
            rx.await.unwrap_or(PermissionAnswer::Deny)
        })
    }
}

pub struct AgentOptions {
    pub workspace: PathBuf,
    pub provider_id: String,
    pub model: String,
    pub config: CodedConfig,
    pub mode: ModeDefinition,
    pub confirm: Option<Arc<dyn Approval>>,
    pub yolo: bool,
    pub auto_approve: bool,
    pub context_window: Option<u64>,
    pub messages: Vec<ChatMessage>,
    pub usage: Usage,
    pub extra_instructions: Option<String>,
}
pub struct Agent {
    options: AgentOptions,
    provider: Box<dyn Provider>,
    tools: ToolRegistry,
    permissions: PermissionEngine,
    pub messages: Vec<ChatMessage>,
    totals: Usage,
    system_prompt: Option<String>,
    busy: Arc<AtomicBool>,
}
struct BusyGuard(Arc<AtomicBool>);
impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Agent {
    pub fn new(provider: Box<dyn Provider>, mut options: AgentOptions) -> Result<Self> {
        let tools = ToolRegistry::new(&options.config)?;
        let permissions = PermissionEngine::new(
            options.mode.clone(),
            options.config.permissions.clone(),
            options.yolo,
            options.auto_approve,
        );
        let messages = std::mem::take(&mut options.messages);
        let totals = Usage {
            input_tokens: Some(options.usage.input_tokens.unwrap_or(0)),
            output_tokens: Some(options.usage.output_tokens.unwrap_or(0)),
        };
        Ok(Self {
            options,
            provider,
            tools,
            permissions,
            messages,
            totals,
            system_prompt: None,
            busy: Arc::new(AtomicBool::new(false)),
        })
    }
    pub fn usage(&self) -> Usage {
        self.totals
    }
    pub fn is_busy(&self) -> bool {
        self.busy.load(Ordering::Acquire)
    }
    pub fn mode(&self) -> &ModeDefinition {
        &self.options.mode
    }
    pub fn model(&self) -> &str {
        &self.options.model
    }
    pub fn available_tools(&self) -> Vec<String> {
        self.tools
            .for_mode(&self.options.mode)
            .iter()
            .map(|t| t.name.clone())
            .collect()
    }
    pub fn update_mode(&mut self, mode: ModeDefinition) {
        self.options.mode = mode.clone();
        self.permissions.update_mode(mode);
        self.system_prompt = None;
    }
    pub fn reset(&mut self) {
        self.messages.clear();
        self.totals = Usage {
            input_tokens: Some(0),
            output_tokens: Some(0),
        };
        self.permissions.reset_session_approvals();
    }
    /// Retain a suffix without leading tool results; leave usage totals unchanged.
    pub fn retain_recent(&mut self, count: usize) -> usize {
        let mut start = self.messages.len().saturating_sub(count);
        while start < self.messages.len()
            && matches!(self.messages[start], ChatMessage::Tool { .. })
        {
            start += 1;
        }
        self.messages.drain(..start);
        self.messages.len()
    }
    /// Prepare an owned provider request without duplicating discarded history.
    pub fn prepare_messages(&self, system: &str) -> Vec<ChatMessage> {
        let window = self
            .options
            .context_window
            .unwrap_or(self.options.config.limits.context_tokens);
        let budget = 8000usize.max((window as f64 * 0.8).floor() as usize);
        let messages: Vec<Cow<'_, ChatMessage>> = self
            .messages
            .iter()
            .enumerate()
            .map(|(i, m)| compress_message(m, i, self.messages.len()))
            .collect();
        let mut tokens = text::estimate_tokens(system)
            + messages
                .iter()
                .map(|message| estimate_message(message))
                .sum::<usize>();
        let mut start = 0;
        while tokens > budget && messages.len() - start > 2 {
            tokens = tokens.saturating_sub(estimate_message(&messages[start]));
            let paired = matches!(messages[start].as_ref(),ChatMessage::Assistant{tool_calls:Some(calls),..} if !calls.is_empty());
            start += 1;
            if paired {
                while start < messages.len()
                    && matches!(messages[start].as_ref(), ChatMessage::Tool { .. })
                {
                    tokens = tokens.saturating_sub(estimate_message(&messages[start]));
                    start += 1;
                }
            }
        }
        while start < messages.len() && matches!(messages[start].as_ref(), ChatMessage::Tool { .. })
        {
            start += 1;
        }
        messages
            .into_iter()
            .skip(start)
            .map(Cow::into_owned)
            .collect()
    }
    pub fn run<'a>(
        &'a mut self,
        user_text: &str,
        cancel: CancellationToken,
    ) -> Pin<Box<dyn Stream<Item = AgentEvent> + Send + 'a>> {
        let trimmed = user_text.trim().to_owned();
        Box::pin(async_stream::stream! {
            if self.busy.swap(true,Ordering::AcqRel){yield AgentEvent::Error{error:AgentFailure{code:ErrorCode::Unknown,message:"The agent is already running.".into()}};return;}
            let _guard=BusyGuard(self.busy.clone());if trimmed.is_empty(){return;}
            self.messages.push(ChatMessage::User{content:trimmed});yield AgentEvent::TurnStart;
            let system=if let Some(system)=&self.system_prompt {system.clone()}else{
                match prompt::build_system_prompt(&self.options.workspace,&self.options.mode,&self.options.model,&self.options.provider_id,self.options.extra_instructions.as_deref(),&cancel).await {
                    Ok(system)=>{self.system_prompt=Some(system.clone());system},Err(error)=>{yield AgentEvent::Error{error:error.into()};return;}
                }
            };
            let tools=self.tools.for_mode(&self.options.mode);
            for _ in 0..self.options.config.limits.max_steps {
                if cancel.is_cancelled(){yield AgentEvent::TurnEnd{usage:self.totals};return;}
                yield AgentEvent::AssistantStart;let mut text=String::new();let mut calls=vec![];let mut request_usage=Usage{input_tokens:Some(0),output_tokens:Some(0)};let mut failure=None;
                {
                    let request=ChatRequest{model:self.options.model.clone(),system:system.clone(),messages:self.prepare_messages(&system),tools:tools.clone(),temperature:self.options.config.temperature,max_tokens:self.options.config.max_tokens,cancel:cancel.clone()};
                    let mut stream=self.provider.stream(request);
                    loop {
                        let event=tokio::select! {_=cancel.cancelled()=>Some(Err(CodedError::new(ErrorCode::Aborted,"Request aborted."))),next=stream.next()=>next};
                        let Some(event)=event else{break;};
                        match event {
                            Ok(ProviderEvent::Text{delta})=>{text.push_str(&delta);yield AgentEvent::Text{delta};},
                            Ok(ProviderEvent::ToolCall{call})=>calls.push(call),
                            Ok(ProviderEvent::Usage{usage})=>{request_usage.input_tokens=Some(request_usage.input_tokens.unwrap_or(0).max(usage.input_tokens.unwrap_or(0)));request_usage.output_tokens=Some(request_usage.output_tokens.unwrap_or(0).max(usage.output_tokens.unwrap_or(0)));},
                            Ok(ProviderEvent::Done{..})=>{},Err(error)=>{failure=Some(error);break;},
                        }
                    }
                }
                if let Some(error)=failure {
                    if error.code==ErrorCode::Aborted || cancel.is_cancelled() {
                        if !text.trim().is_empty(){let message=ChatMessage::Assistant{content:text,tool_calls:None};self.messages.push(message.clone());yield AgentEvent::AssistantEnd{message};}
                        yield AgentEvent::TurnEnd{usage:self.totals};return;
                    }
                    yield AgentEvent::Error{error:error.into()};return;
                }
                self.totals.input_tokens=Some(self.totals.input_tokens.unwrap_or(0).saturating_add(request_usage.input_tokens.unwrap_or(0)));
                self.totals.output_tokens=Some(self.totals.output_tokens.unwrap_or(0).saturating_add(request_usage.output_tokens.unwrap_or(0)));
                let mut seen=HashSet::new();calls.retain(|c|seen.insert(if c.id.is_empty(){format!("{}:{}",c.name,serde_json::Value::Object(c.input.clone()))}else{c.id.clone()}));
                if text.trim().is_empty() && calls.is_empty(){yield AgentEvent::Error{error:AgentFailure{code:ErrorCode::Provider,message:"The model returned an empty response.".into()}};yield AgentEvent::TurnEnd{usage:self.totals};return;}
                let message=ChatMessage::Assistant{content:text,tool_calls:(!calls.is_empty()).then(||calls.clone())};self.messages.push(message.clone());yield AgentEvent::AssistantEnd{message};
                if calls.is_empty(){yield AgentEvent::TurnEnd{usage:self.totals};return;}
                for call in calls {
                    if cancel.is_cancelled(){yield AgentEvent::TurnEnd{usage:self.totals};return;}
                    yield AgentEvent::ToolStart{call:call.clone()};let result=self.execute_tool(&call,&cancel).await;
                    self.messages.push(ChatMessage::Tool{result:result.clone()});yield AgentEvent::ToolEnd{call,result};
                }
            }
            yield AgentEvent::Error{error:AgentFailure{code:ErrorCode::Unknown,message:format!("Stopped after {} tool steps without finishing. Ask me to continue, or break the task into smaller pieces.",self.options.config.limits.max_steps)}};
            yield AgentEvent::TurnEnd{usage:self.totals};
        })
    }

    async fn execute_tool(&mut self, call: &ToolCall, cancel: &CancellationToken) -> ToolResult {
        let error = |content: String| ToolResult {
            tool_call_id: call.id.clone(),
            name: call.name.clone(),
            content,
            is_error: Some(true),
            metadata: None,
        };
        let Some(tool) = self.tools.get(&call.name) else {
            return error(format!(
                "Unknown tool \"{}\". Available tools: {}.",
                call.name,
                self.available_tools().join(", ")
            ));
        };
        if let Some(raw) = call.input.get("__parse_error") {
            return error(format!(
                "Could not parse the tool arguments as JSON. Re-issue the call with valid JSON. Raw: {}",
                text::utf16_slice(raw.as_str().unwrap_or(""), 0, 500)
            ));
        }
        let shell = tool.category == crate::types::PermissionCategory::Shell;
        let mut decision =
            self.permissions
                .decide(&call.name, tool.category, self.options.confirm.is_some());
        let mut approval = "policy-denied";
        let audit = |mut result: ToolResult, decision: &str| {
            if shell {
                result.metadata.get_or_insert_with(Default::default).insert(
                    "permissionAudit".into(),
                    json!({"category":"shell","risk":"os-shell","scope":"once","decision":decision}),
                );
            }
            result
        };
        if decision == Authorization::NeedsApproval {
            let preview = self
                .tools
                .preview(&call.name, &call.input, &self.options.workspace)
                .await;
            let (summary, diff, reason, warning) = match preview {
                Ok(p) => (p.summary, p.diff, p.reason, p.warning),
                Err(_) if shell => {
                    return audit(
                        error(
                            "Shell command refused: a valid, safe-to-display preview is required."
                                .into(),
                        ),
                        "preview-denied",
                    );
                }
                Err(_) => (
                    format!("{} {}", call.name, json!(call.input)),
                    None,
                    None,
                    None,
                ),
            };
            if let Some(confirm) = &self.options.confirm {
                let request = PermissionRequest {
                    tool: call.name.clone(),
                    category: tool.category,
                    input: call.input.clone(),
                    summary,
                    diff,
                    reason,
                    warning,
                };
                let answer = tokio::select! {_=cancel.cancelled()=>PermissionAnswer::Deny,answer=confirm.confirm(request)=>answer};
                approval = if answer == PermissionAnswer::Deny {
                    "user-denied"
                } else {
                    "approved-once"
                };
                let answer = if shell && answer == PermissionAnswer::Always {
                    PermissionAnswer::Allow
                } else {
                    answer
                };
                decision = self.permissions.answer(&call.name, answer);
            }
        }
        if let Authorization::Denied(reason) = decision {
            return audit(
                error(format!(
                    "Permission denied: {reason}. Do not retry the same action; adapt or ask the user."
                )),
                approval,
            );
        }
        if decision != Authorization::Allowed {
            return error("Permission denied: not allowed. Do not retry the same action; adapt or ask the user.".into());
        }
        let start = Instant::now();
        let result = match self
            .tools
            .run(
                &call.name,
                call.input.clone(),
                self.options.workspace.clone(),
                cancel.clone(),
            )
            .await
        {
            Ok(mut output) => {
                output
                    .metadata
                    .entry("durationMs")
                    .or_insert_with(|| json!(start.elapsed().as_millis() as u64));
                ToolResult {
                    tool_call_id: call.id.clone(),
                    name: call.name.clone(),
                    content: text::truncate_middle(
                        &output.content,
                        usize::try_from(self.options.config.limits.max_output_chars)
                            .unwrap_or(usize::MAX),
                        "truncated",
                    ),
                    is_error: output.is_error,
                    metadata: Some(output.metadata),
                }
            }
            Err(failure) if failure.code == ErrorCode::Aborted || cancel.is_cancelled() => {
                error("Aborted by the user.".into())
            }
            Err(failure) => error(format!("{} failed: {}", call.name, failure.message)),
        };
        audit(result, approval)
    }
}

fn estimate_message(message: &ChatMessage) -> usize {
    match message {
        ChatMessage::Tool { result } => text::estimate_tokens(&result.content) + 20,
        ChatMessage::User { content } => text::estimate_tokens(content) + 10,
        ChatMessage::Assistant {
            content,
            tool_calls,
        } => {
            text::estimate_tokens(content)
                + 10
                + tool_calls
                    .iter()
                    .flatten()
                    .map(|c| text::estimate_tokens(&json!(c.input).to_string()) + 20)
                    .sum::<usize>()
        }
    }
}
fn compress_message(message: &ChatMessage, index: usize, total: usize) -> Cow<'_, ChatMessage> {
    if index >= total.saturating_sub(8) {
        return Cow::Borrowed(message);
    }
    match message {
        ChatMessage::Tool { result } if result.content.encode_utf16().count() > 4000 => {
            Cow::Owned(ChatMessage::Tool {
                result: ToolResult {
                    tool_call_id: result.tool_call_id.clone(),
                    name: result.name.clone(),
                    content: text::truncate_middle(
                        &result.content,
                        4000,
                        "older tool output truncated",
                    ),
                    is_error: result.is_error,
                    metadata: result.metadata.clone(),
                },
            })
        }
        ChatMessage::Assistant {
            content,
            tool_calls: Some(calls),
        } if calls.iter().any(|call| {
            ["write_file", "edit_file"].contains(&call.name.as_str())
                && ["content", "old_string", "new_string"].iter().any(|key| {
                    call.input
                        .get(*key)
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(|value| value.encode_utf16().count() > 500)
                })
        }) =>
        {
            let calls = calls
                .iter()
                .map(|call| {
                    let file_edit = ["write_file", "edit_file"].contains(&call.name.as_str());
                    ToolCall {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        input: call
                            .input
                            .iter()
                            .map(|(key, value)| {
                                let value = if file_edit
                                    && ["content", "old_string", "new_string"]
                                        .contains(&key.as_str())
                                    && value
                                        .as_str()
                                        .is_some_and(|text| text.encode_utf16().count() > 500)
                                {
                                    json!(
                                        "[omitted from older history — re-read the file if needed]"
                                    )
                                } else {
                                    value.clone()
                                };
                                (key.clone(), value)
                            })
                            .collect(),
                    }
                })
                .collect();
            Cow::Owned(ChatMessage::Assistant {
                content: content.clone(),
                tool_calls: Some(calls),
            })
        }
        _ => Cow::Borrowed(message),
    }
}
