//! Bounded native frontend worker. Agent state stays on its own thread; frontends
//! render typed events and answer permissions without blocking their event loops.
use crate::{
    CodedError, ErrorCode, Result,
    agent::{Agent, AgentEvent, AgentFailure, AgentOptions, ChannelApproval, PendingPermission},
    catalog,
    config::CodedConfig,
    modes,
    providers::HttpProvider,
    session::{SaveSession, SessionStore},
    text,
    types::{ChatMessage, SessionData, SessionMeta, Usage},
};
use futures_util::StreamExt;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct ClientSnapshot {
    pub messages: Vec<ChatMessage>,
    pub usage: Usage,
    pub session: Option<SessionMeta>,
    pub model_ref: String,
    pub mode_id: String,
}
pub enum ClientEvent {
    Agent(AgentEvent),
    Permission(PendingPermission),
    Ready(ClientSnapshot),
    /// Sent only after the active turn and its persistence attempt have ended.
    TurnFinished,
    Failed(AgentFailure),
}

pub struct ClientOptions {
    pub workspace: PathBuf,
    pub config_dir: PathBuf,
    pub config: CodedConfig,
    pub model_ref: String,
    pub mode_id: String,
    pub resume: Option<SessionData>,
    pub yolo: bool,
}
enum Command {
    Run {
        text: String,
        cancel: CancellationToken,
    },
    Configure {
        config: Box<CodedConfig>,
        model_ref: String,
        mode_id: String,
    },
    Resume(Box<SessionData>),
    Clear,
    Compact,
    Fork,
    Shutdown,
}

pub struct Client {
    commands: SyncSender<Command>,
    events: Receiver<ClientEvent>,
    cancel: Option<CancellationToken>,
    running: bool,
}
impl Client {
    pub fn spawn(options: ClientOptions) -> Result<Self> {
        let (commands, receiver) = mpsc::sync_channel(16);
        let (sender, events) = mpsc::sync_channel(128);
        std::thread::Builder::new()
            .name("coded-agent".into())
            .spawn(move || worker(options, receiver, sender))
            .map_err(|e| {
                CodedError::caused_by(ErrorCode::Unknown, "Could not start agent worker.", e)
            })?;
        Ok(Self {
            commands,
            events,
            cancel: None,
            running: false,
        })
    }
    fn send(&self, command: Command) -> Result<()> {
        self.commands.try_send(command).map_err(|_| {
            CodedError::new(
                ErrorCode::Unknown,
                "Agent worker is unavailable or its command queue is full.",
            )
        })
    }
    fn require_idle(&self) -> Result<()> {
        if self.running {
            Err(CodedError::new(
                ErrorCode::Unknown,
                "Stop the current turn before changing the session.",
            ))
        } else {
            Ok(())
        }
    }
    pub fn run(&mut self, text: String) -> Result<()> {
        self.require_idle()?;
        let cancel = CancellationToken::new();
        self.send(Command::Run {
            text,
            cancel: cancel.clone(),
        })?;
        self.cancel = Some(cancel);
        self.running = true;
        Ok(())
    }
    pub fn abort(&self) {
        if let Some(cancel) = &self.cancel {
            cancel.cancel();
        }
    }
    pub fn is_running(&self) -> bool {
        self.running
    }
    pub fn configure(&self, config: CodedConfig, model_ref: String, mode_id: String) -> Result<()> {
        self.require_idle()?;
        self.send(Command::Configure {
            config: Box::new(config),
            model_ref,
            mode_id,
        })
    }
    pub fn resume(&self, data: SessionData) -> Result<()> {
        self.require_idle()?;
        self.send(Command::Resume(Box::new(data)))
    }
    pub fn clear(&self) -> Result<()> {
        self.require_idle()?;
        self.send(Command::Clear)
    }
    pub fn compact(&self) -> Result<()> {
        self.require_idle()?;
        self.send(Command::Compact)
    }
    pub fn fork(&self) -> Result<()> {
        self.require_idle()?;
        self.send(Command::Fork)
    }
    pub fn poll(&mut self) -> Result<Option<ClientEvent>> {
        match self.events.try_recv() {
            Ok(event) => {
                if matches!(event, ClientEvent::TurnFinished) {
                    self.running = false;
                    self.cancel = None;
                }
                Ok(Some(event))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(CodedError::new(
                ErrorCode::Unknown,
                "Agent worker disconnected.",
            )),
        }
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        self.abort();
        let _ = self.commands.try_send(Command::Shutdown);
    }
}

fn build_agent(
    options: &ClientOptions,
    snapshot: &ClientSnapshot,
    approval: Arc<ChannelApproval>,
) -> Result<Agent> {
    let (provider, model, window) = HttpProvider::resolve(&options.config, &snapshot.model_ref)?;
    Agent::new(
        Box::new(provider),
        AgentOptions {
            workspace: options.workspace.clone(),
            provider_id: catalog::parse_model_ref(&snapshot.model_ref).0,
            model,
            config: options.config.clone(),
            mode: modes::get_mode(&options.config, &snapshot.mode_id)?,
            confirm: Some(approval),
            yolo: options.yolo,
            auto_approve: false,
            context_window: Some(window),
            messages: snapshot.messages.clone(),
            usage: snapshot.usage,
            extra_instructions: None,
        },
    )
}
fn fail(sender: &SyncSender<ClientEvent>, error: CodedError) -> bool {
    sender.send(ClientEvent::Failed(error.into())).is_ok()
}

fn worker(
    mut options: ClientOptions,
    commands: Receiver<Command>,
    sender: SyncSender<ClientEvent>,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            fail(
                &sender,
                CodedError::caused_by(ErrorCode::Unknown, "Could not initialize agent runtime.", e),
            );
            return;
        }
    };
    let (permission_tx, mut permission_rx) = tokio::sync::mpsc::channel(1);
    let approval = Arc::new(ChannelApproval::new(permission_tx));
    let store = SessionStore::new(options.workspace.clone(), &options.config_dir);
    let mut snapshot = ClientSnapshot {
        messages: options
            .resume
            .as_ref()
            .map(|d| d.messages.clone())
            .unwrap_or_default(),
        usage: options
            .resume
            .as_ref()
            .and_then(|d| d.usage)
            .unwrap_or_default(),
        session: options.resume.as_ref().map(|d| d.meta.clone()),
        model_ref: options.model_ref.clone(),
        mode_id: options.mode_id.clone(),
    };
    let mut agent = match build_agent(&options, &snapshot, approval.clone()) {
        Ok(a) => Some(a),
        Err(e) => {
            if !fail(&sender, e) {
                return;
            }
            None
        }
    };
    if sender.send(ClientEvent::Ready(snapshot.clone())).is_err() {
        return;
    }
    while let Ok(command) = commands.recv() {
        match command {
            Command::Shutdown => return,
            Command::Run { text, cancel } => {
                if agent.is_none() {
                    match build_agent(&options, &snapshot, approval.clone()) {
                        Ok(a) => agent = Some(a),
                        Err(e) => {
                            if !fail(&sender, e) {
                                return;
                            }
                            if sender.send(ClientEvent::TurnFinished).is_err() {
                                return;
                            }
                            continue;
                        }
                    }
                }
                let Some(active) = agent.as_mut() else {
                    continue;
                };
                let connected=runtime.block_on(async {
                    let mut stream=active.run(&text,cancel.clone());
                    loop {tokio::select! {
                        pending=permission_rx.recv()=>{if let Some(pending)=pending && sender.send(ClientEvent::Permission(pending)).is_err(){cancel.cancel();return false;}},
                        event=stream.next()=>match event {Some(event)=>{if sender.send(ClientEvent::Agent(event)).is_err(){cancel.cancel();return false;}},None=>break},
                    }}true
                });
                if !connected {
                    return;
                }
                snapshot.messages = active.messages.clone();
                snapshot.usage = active.usage();
                let title = snapshot
                    .messages
                    .iter()
                    .find_map(|m| {
                        if let ChatMessage::User { content } = m {
                            Some(crate::session::session_title(content))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "Untitled session".into());
                match store.save(
                    &snapshot.messages,
                    SaveSession {
                        id: snapshot.session.as_ref().map(|m| m.id.clone()),
                        title,
                        model: snapshot.model_ref.clone(),
                        mode: snapshot.mode_id.clone(),
                        usage: Some(snapshot.usage),
                        ..Default::default()
                    },
                ) {
                    Ok(meta) => snapshot.session = Some(meta),
                    Err(e) => {
                        if !fail(&sender, e) {
                            return;
                        }
                    }
                }
                if sender.send(ClientEvent::TurnFinished).is_err() {
                    return;
                }
            }
            Command::Configure {
                config,
                model_ref,
                mode_id,
            } => {
                options.config = *config;
                snapshot.model_ref = model_ref;
                snapshot.mode_id = mode_id;
                agent = match build_agent(&options, &snapshot, approval.clone()) {
                    Ok(a) => Some(a),
                    Err(e) => {
                        if !fail(&sender, e) {
                            return;
                        }
                        None
                    }
                };
            }
            Command::Resume(data) => {
                snapshot = ClientSnapshot {
                    messages: data.messages,
                    usage: data.usage.unwrap_or_default(),
                    model_ref: data.meta.model.clone(),
                    mode_id: data.meta.mode.clone(),
                    session: Some(data.meta),
                };
                agent = match build_agent(&options, &snapshot, approval.clone()) {
                    Ok(a) => Some(a),
                    Err(e) => {
                        if !fail(&sender, e) {
                            return;
                        }
                        None
                    }
                };
            }
            Command::Clear => {
                if let Some(agent) = &mut agent {
                    agent.reset();
                }
                snapshot.messages.clear();
                snapshot.usage = Usage::default();
                snapshot.session = None;
            }
            Command::Compact => {
                if let Some(agent) = &mut agent {
                    agent.retain_recent(8);
                    snapshot.messages = agent.messages.clone();
                }
            }
            Command::Fork => {
                if snapshot.messages.is_empty() {
                    if !fail(
                        &sender,
                        CodedError::config("There is no conversation to fork."),
                    ) {
                        return;
                    }
                } else {
                    let parent_id = snapshot.session.as_ref().map(|s| s.id.clone());
                    let title = text::utf16_slice(
                        &format!("Fork of {}", parent_id.as_deref().unwrap_or("session")),
                        0,
                        64,
                    );
                    match store.save(
                        &snapshot.messages,
                        SaveSession {
                            title,
                            model: snapshot.model_ref.clone(),
                            mode: snapshot.mode_id.clone(),
                            parent_id,
                            usage: Some(snapshot.usage),
                            ..Default::default()
                        },
                    ) {
                        Ok(meta) => snapshot.session = Some(meta),
                        Err(e) => {
                            if !fail(&sender, e) {
                                return;
                            }
                        }
                    }
                }
            }
        }
        if sender.send(ClientEvent::Ready(snapshot.clone())).is_err() {
            return;
        }
    }
}
