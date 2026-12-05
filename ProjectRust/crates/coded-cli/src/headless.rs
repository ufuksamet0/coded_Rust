use crate::args::CliOptions;
use coded_core::{
    CodedError, ErrorCode, Result,
    agent::{Agent, AgentEvent, AgentOptions, Approval},
    config::CodedConfig,
    modes,
    providers::HttpProvider,
    text,
    types::{PermissionAnswer, PermissionRequest, SessionData},
};
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::{
    future::Future,
    io::Write,
    path::PathBuf,
    pin::Pin,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

pub struct HeadlessContext {
    pub workspace: PathBuf,
    pub config: CodedConfig,
    pub model_ref: String,
    pub mode_id: String,
    pub resume: Option<SessionData>,
}
struct RefuseApproval {
    messages: Arc<Mutex<Vec<String>>>,
}
impl Approval for RefuseApproval {
    fn confirm(
        &self,
        request: PermissionRequest,
    ) -> Pin<Box<dyn Future<Output = PermissionAnswer> + Send + '_>> {
        Box::pin(async move {
            let category = serde_json::to_value(request.category)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            if let Ok(mut messages) = self.messages.lock() {
                messages.push(format!("Blocked {category} action: {}. Re-run with --yes to approve tool actions automatically.",request.summary));
            }
            PermissionAnswer::Deny
        })
    }
}

fn io_error(error: std::io::Error) -> CodedError {
    CodedError::caused_by(ErrorCode::Unknown, "Could not write CLI output.", error)
}
fn emit(writer: &mut impl Write, event: Value) -> Result<()> {
    writeln!(writer, "{event}").map_err(io_error)?;
    writer.flush().map_err(io_error)
}
fn describe_call(call: &coded_core::types::ToolCall) -> String {
    let pick = |key: &str| call.input.get(key).and_then(Value::as_str).unwrap_or("");
    match call.name.as_str() {
        "read_file" | "write_file" | "edit_file" => {
            format!("{} {}", call.name, pick("path")).trim().into()
        }
        "list_dir" => format!(
            "list_dir {}",
            call.input
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or(".")
        ),
        "glob" => format!("glob {}", pick("pattern")),
        "grep" => format!("grep {}", pick("pattern")),
        "run_command" => {
            let command = pick("command");
            format!(
                "$ {}",
                if command.encode_utf16().count() > 100 {
                    format!("{}…", text::utf16_slice(command, 0, 97))
                } else {
                    command.into()
                }
            )
        }
        _ => call.name.clone(),
    }
}

pub async fn run_headless(
    options: &CliOptions,
    context: HeadlessContext,
    cancel: CancellationToken,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> Result<i32> {
    let Some(prompt) = options
        .prompt
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        writeln!(
            stderr,
            "No prompt given. Use -p \"<prompt>\" or pipe text on stdin."
        )
        .map_err(io_error)?;
        return Ok(1);
    };
    let mode = modes::get_mode(&context.config, &context.mode_id)?;
    let (provider, model, context_window) =
        match HttpProvider::resolve(&context.config, &context.model_ref) {
            Ok(resolved) => resolved,
            Err(error) => {
                writeln!(stderr, "error: {}", error.message).map_err(io_error)?;
                return Ok(1);
            }
        };
    let refused = Arc::new(Mutex::new(vec![]));
    let confirm = Arc::new(RefuseApproval {
        messages: refused.clone(),
    });
    let messages = context
        .resume
        .as_ref()
        .map(|d| d.messages.clone())
        .unwrap_or_default();
    let usage = context
        .resume
        .as_ref()
        .and_then(|d| d.usage)
        .unwrap_or_default();
    let mut agent = Agent::new(
        Box::new(provider),
        AgentOptions {
            workspace: context.workspace,
            provider_id: coded_core::catalog::parse_model_ref(&context.model_ref).0,
            model,
            config: context.config,
            mode,
            confirm: Some(confirm),
            yolo: options.yolo,
            auto_approve: options.yes,
            context_window: Some(context_window),
            messages,
            usage,
            extra_instructions: None,
        },
    )?;
    let mut wrote_text = false;
    let mut failed = false;
    {
        let mut stream = agent.run(prompt, cancel.clone());
        while let Some(event) = stream.next().await {
            let pending = refused
                .lock()
                .map(|mut q| std::mem::take(&mut *q))
                .unwrap_or_default();
            for line in pending {
                writeln!(stderr, "{line}").map_err(io_error)?;
            }
            match event {
                AgentEvent::TurnStart => {
                    if options.json {
                        emit(stdout, json!({"type":"turn_start"}))?;
                    }
                }
                AgentEvent::AssistantStart => {
                    if options.json {
                        emit(stdout, json!({"type":"assistant_start"}))?;
                    }
                }
                AgentEvent::Text { delta } => {
                    if !delta.is_empty() {
                        if options.json {
                            emit(stdout, json!({"type":"text","delta":delta}))?;
                        } else {
                            wrote_text = true;
                            write!(stdout, "{delta}").map_err(io_error)?;
                            stdout.flush().map_err(io_error)?;
                        }
                    }
                }
                AgentEvent::AssistantEnd { message } => {
                    if options.json {
                        emit(
                            stdout,
                            json!({"type":"assistant_end","content":message.content()}),
                        )?;
                    } else if wrote_text {
                        writeln!(stdout).map_err(io_error)?;
                        wrote_text = false;
                    }
                }
                AgentEvent::ToolStart { call } => {
                    if options.json {
                        emit(
                            stdout,
                            json!({"type":"tool_start","id":call.id,"name":call.name,"input":call.input}),
                        )?;
                    } else {
                        if wrote_text {
                            writeln!(stdout).map_err(io_error)?;
                            wrote_text = false;
                        }
                        writeln!(stderr, "→ {}", describe_call(&call)).map_err(io_error)?;
                    }
                }
                AgentEvent::ToolEnd { result, .. } => {
                    if options.json {
                        emit(
                            stdout,
                            json!({"type":"tool_end","id":result.tool_call_id,"name":result.name,"content":result.content,"isError":result.is_error.unwrap_or(false),"metadata":result.metadata.unwrap_or_default()}),
                        )?;
                    } else {
                        let meta = result.metadata.unwrap_or_default();
                        let description =
                            if let Some(code) = meta.get("exitCode").and_then(Value::as_i64) {
                                format!("exit {code}")
                            } else if let Some(bytes) = meta.get("bytes").and_then(Value::as_u64) {
                                format!("{bytes} bytes")
                            } else if let Some(count) = meta.get("count").and_then(Value::as_u64) {
                                format!("{count} matches")
                            } else if result.is_error == Some(true) {
                                "error".into()
                            } else {
                                "done".into()
                            };
                        writeln!(stderr, "  ← {description}").map_err(io_error)?;
                    }
                }
                AgentEvent::TurnEnd { usage } => {
                    if options.json {
                        emit(
                            stdout,
                            json!({"type":"usage","inputTokens":usage.input_tokens,"outputTokens":usage.output_tokens}),
                        )?;
                    }
                }
                AgentEvent::Error { error } => {
                    failed = true;
                    if options.json {
                        emit(
                            stdout,
                            json!({"type":"error","message":error.message,"code":error.code}),
                        )?;
                    } else {
                        if wrote_text {
                            writeln!(stdout).map_err(io_error)?;
                            wrote_text = false;
                        }
                        writeln!(stderr, "error: {}", error.message).map_err(io_error)?;
                    }
                }
            }
        }
    }
    if options.json {
        emit(
            stdout,
            json!({"type":"done","interrupted":cancel.is_cancelled(),"usage":agent.usage(),"messages":agent.messages.len()}),
        )?;
    } else if wrote_text {
        writeln!(stdout).map_err(io_error)?;
    }
    Ok(if cancel.is_cancelled() {
        130
    } else if failed {
        1
    } else {
        0
    })
}
