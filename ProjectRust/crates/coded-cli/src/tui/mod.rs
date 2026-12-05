pub mod commands;
pub mod diff;
pub mod editor;
pub mod files;
pub mod geometry;
pub mod markdown;
pub mod palette;
pub mod permission;
mod render;
pub mod transcript;
pub mod usage;
pub mod window;
use crate::{args::CliOptions, headless::HeadlessContext};
use coded_core::{
    CodedError, ErrorCode, Result,
    agent::{AgentEvent, PendingPermission},
    catalog::{self, ModelInfo},
    client::{Client, ClientEvent, ClientOptions},
    config::{self, ConfigEnvironment, ProviderConfig, Theme},
    model_client::ModelClient,
    modes,
    session::SessionStore,
    types::{ChatMessage, SessionMeta, Usage},
};
use crossterm::{
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers, MouseEventKind,
    },
    execute,
};
use editor::Editor;
use std::{
    cell::RefCell,
    io::{self, Write},
    path::PathBuf,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

enum Overlay {
    Help,
    Models,
    Modes,
    Sessions,
    Providers,
    Provider {
        id: String,
        key: Editor,
        url: Editor,
        field: usize,
    },
}
struct State {
    env: ConfigEnvironment,
    workspace: PathBuf,
    config: config::CodedConfig,
    model: String,
    mode: String,
    client: Client,
    timeline: transcript::Timeline,
    transcript_sync: Option<Vec<ChatMessage>>,
    usage: Usage,
    input: Editor,
    history: Vec<String>,
    history_index: Option<usize>,
    streaming: Option<String>,
    tool: Option<transcript::RunningTool>,
    permission: Option<PendingPermission>,
    permission_ui: permission::PermissionUi,
    overlay: Option<Overlay>,
    selection: usize,
    query: Editor,
    models: Vec<ModelInfo>,
    sessions: Vec<SessionMeta>,
    busy: bool,
    verbose: bool,
    scroll: usize,
    completion: usize,
    command_search: commands::CommandSearch,
    quit: bool,
    force_redraw: bool,
    pause_after_tool: bool,
    started: Instant,
    usage_tracker: usage::UsageTracker,
    files: Vec<String>,
    file_preview: files::PreviewCache,
    markdown: RefCell<markdown::MarkdownCache>,
    monitor: render::Monitor,
    discovery: ModelClient,
    cancel: CancellationToken,
}
struct Restore;
impl Drop for Restore {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            crossterm::cursor::Show,
            crossterm::style::ResetColor
        );
        let _ = writeln!(io::stdout());
    }
}
fn io_error(error: io::Error) -> CodedError {
    CodedError::caused_by(
        ErrorCode::Unknown,
        format!("Terminal operation failed: {error}"),
        error,
    )
}
pub fn run(
    options: CliOptions,
    context: HeadlessContext,
    env: ConfigEnvironment,
    initial: Option<String>,
    cancel: CancellationToken,
) -> Result<i32> {
    let initial_messages = context
        .resume
        .as_ref()
        .map(|data| data.messages.clone())
        .unwrap_or_default();
    let client = Client::spawn(ClientOptions {
        workspace: context.workspace.clone(),
        config_dir: env.config_dir(),
        config: context.config.clone(),
        model_ref: context.model_ref.clone(),
        mode_id: context.mode_id.clone(),
        resume: context.resume,
        yolo: options.yolo,
    })?;
    let discovery = ModelClient::spawn()?;
    let files = files::scan(&context.workspace);
    let monitor = render::Monitor::new(&context.workspace);
    let mut state = State {
        env,
        workspace: context.workspace,
        config: context.config,
        model: context.model_ref,
        mode: context.mode_id,
        client,
        timeline: transcript::Timeline::default(),
        transcript_sync: Some(initial_messages),
        usage: Usage::default(),
        input: Editor::default(),
        history: vec![],
        history_index: None,
        streaming: None,
        tool: None,
        permission: None,
        permission_ui: permission::PermissionUi::default(),
        overlay: None,
        selection: 0,
        query: Editor::default(),
        models: vec![],
        sessions: vec![],
        busy: false,
        verbose: false,
        scroll: 0,
        completion: 0,
        command_search: commands::CommandSearch::default(),
        quit: false,
        force_redraw: false,
        pause_after_tool: false,
        started: Instant::now(),
        usage_tracker: usage::UsageTracker::default(),
        files,
        file_preview: files::PreviewCache::default(),
        markdown: RefCell::new(markdown::MarkdownCache::default()),
        monitor,
        discovery,
        cancel,
    };
    state.refresh_models();
    // Receive initial state before accepting a prompt or replacing its model/config.
    let deadline = Instant::now() + Duration::from_secs(10);
    while !state.poll()? {
        if Instant::now() > deadline {
            return Err(CodedError::new(
                ErrorCode::Unknown,
                "Agent worker initialization timed out.",
            ));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    if coded_core::providers::HttpProvider::resolve(&state.config, &state.model).is_err() {
        state.open(Overlay::Providers);
    }
    // Ink's original renderer uses the normal buffer (alternateScreen=false).
    let mut terminal = ratatui::try_init_with_options(ratatui::TerminalOptions {
        viewport: ratatui::Viewport::Fullscreen,
    })
    .map_err(io_error)?;
    let _restore = Restore;
    execute!(io::stdout(), EnableBracketedPaste).map_err(io_error)?;
    if state.overlay.is_none() {
        if let Some(prompt) = initial {
            state.submit(prompt);
        }
    } else if let Some(prompt) = initial {
        state.input.set(prompt);
    }
    while !state.quit && !state.cancel.is_cancelled() {
        state.poll()?;
        state.monitor.refresh();
        match state.discovery.poll() {
            Ok(Some(models)) => state.models = models,
            Ok(None) => {}
            Err(error) => state.error(error),
        }
        if state.force_redraw {
            // Fullscreen redraw owns its cursor; Terminal::clear unnecessarily
            // waits for a cursor-position reply that some terminals lack.
            let (width, height) = crossterm::terminal::size().map_err(io_error)?;
            terminal
                .resize(ratatui::layout::Rect::new(0, 0, width, height))
                .map_err(io_error)?;
            state.force_redraw = false;
        }
        if !state.busy && state.overlay.is_none() && state.permission.is_none() {
            state.file_preview.update(
                &state.workspace,
                &state.files,
                &state.input.text[..state.input.cursor],
                state.completion,
            );
        } else {
            state.file_preview.clear();
        }
        terminal
            .draw(|frame| render::draw(frame, &state))
            .map_err(io_error)?;
        if event::poll(Duration::from_millis(40)).map_err(io_error)? {
            match event::read().map_err(io_error)? {
                Event::Key(key) if key.kind != KeyEventKind::Release => state.key(key),
                Event::Paste(text) => {
                    if state.permission.is_some() {
                        if text.chars().count() == 1 {
                            if let Some(ch) = text.chars().next() {
                                state.permission_key(KeyEvent::new(
                                    KeyCode::Char(ch),
                                    KeyModifiers::NONE,
                                ));
                            }
                        } else if state
                            .permission
                            .as_ref()
                            .is_some_and(|pending| permission::dangerous(&pending.request))
                        {
                            state.permission_ui.paste(&text);
                        }
                    } else if let Some(Overlay::Provider {
                        key, url, field, ..
                    }) = &mut state.overlay
                    {
                        if *field == 0 {
                            key.insert(&text)
                        } else {
                            url.insert(&text)
                        }
                    } else if state.overlay.is_some() {
                        state.query.insert(&text);
                    } else if !state.busy {
                        state.input.insert(&text);
                        state.completion = 0;
                    }
                }
                Event::Resize(_, _) => state.scroll = 0,
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollUp => state.scroll = state.scroll.saturating_add(3),
                    MouseEventKind::ScrollDown => state.scroll = state.scroll.saturating_sub(3),
                    _ => {}
                },
                _ => {}
            }
        }
    }
    state.client.abort();
    Ok(if state.cancel.is_cancelled() { 130 } else { 0 })
}
impl State {
    fn error(&mut self, error: impl std::fmt::Display) {
        self.timeline.error(error.to_string(), None);
    }
    fn notice(&mut self, message: String) {
        self.timeline.notice(message);
    }
    fn store(&self) -> SessionStore {
        SessionStore::new(self.workspace.clone(), &self.env.config_dir())
    }
    fn refresh_models(&mut self) {
        self.models = catalog::list_models(&self.config.providers, true).unwrap_or_default();
        if let Err(error) = self.discovery.refresh(self.config.clone(), true) {
            self.error(error);
        }
    }

    fn poll(&mut self) -> Result<bool> {
        let mut ready = false;
        while let Some(event) = self.client.poll()? {
            match event {
                ClientEvent::Ready(snapshot) => {
                    ready = true;
                    if self
                        .transcript_sync
                        .as_ref()
                        .is_some_and(|expected| *expected == snapshot.messages)
                    {
                        self.timeline = transcript::Timeline::from_messages(&snapshot.messages);
                        self.transcript_sync = None;
                    }
                    self.usage = snapshot.usage;
                    self.model = snapshot.model_ref;
                    self.mode = snapshot.mode_id;
                    self.streaming = None;
                    self.tool = None;
                    self.permission = None;
                    self.busy = self.client.is_running() || self.transcript_sync.is_some();
                }
                ClientEvent::TurnFinished => self.busy = false,
                ClientEvent::Failed(error) => self.error(error.message),
                ClientEvent::Permission(permission) => {
                    self.permission_ui = permission::PermissionUi::new(&permission.request);
                    self.permission = Some(permission);
                }
                ClientEvent::Agent(event) => match event {
                    AgentEvent::TurnStart => {
                        self.busy = true;
                        self.started = Instant::now();
                        self.usage_tracker.start(self.usage);
                    }
                    AgentEvent::AssistantStart => self.streaming = Some(String::new()),
                    AgentEvent::Text { delta } => {
                        self.usage_tracker
                            .text(&delta, self.started.elapsed().as_secs_f64());
                        self.streaming.get_or_insert_default().push_str(&delta);
                    }
                    AgentEvent::AssistantEnd { message } => {
                        self.timeline.message(message, Some(transcript::now()));
                        self.streaming = None;
                    }
                    AgentEvent::ToolStart { call } => {
                        self.tool = Some(transcript::RunningTool {
                            summary: transcript::summarize_call(&call),
                            started: Instant::now(),
                        });
                    }
                    AgentEvent::ToolEnd { result, call } => {
                        self.timeline.tool(&result, &call, transcript::now());
                        self.tool = None;
                        if self.pause_after_tool {
                            self.client.abort();
                            self.pause_after_tool = false;
                        }
                    }
                    AgentEvent::TurnEnd { usage } => {
                        self.usage_tracker.finish(usage);
                        self.usage = usage;
                    }
                    AgentEvent::Error { error } => self.error(error.message),
                },
            }
        }
        Ok(ready)
    }
    fn configure(&mut self, model: String, mode: String) {
        match self.client.configure(self.config.clone(), model, mode) {
            Ok(()) => {}
            Err(error) => self.error(error),
        }
    }
    fn reload(&mut self) {
        match config::load(&self.workspace, &self.env, None, false) {
            Ok(config) => {
                self.config = config;
                self.configure(self.model.clone(), self.mode.clone());
                self.refresh_models();
            }
            Err(error) => self.error(error),
        }
    }
    fn open(&mut self, overlay: Overlay) {
        if self.busy {
            return;
        }
        self.selection = 0;
        self.query.clear();
        if matches!(overlay, Overlay::Sessions) {
            match self.store().list() {
                Ok(sessions) => self.sessions = sessions,
                Err(error) => self.error(error),
            }
        }
        self.overlay = Some(overlay);
    }
    fn submit(&mut self, text: String) {
        if self.busy || self.transcript_sync.is_some() || text.trim().is_empty() {
            return;
        }
        self.input.clear();
        self.history.push(text.clone());
        if self.history.len() > 100 {
            self.history.remove(0);
        }
        self.history_index = None;
        self.completion = 0;
        if let Some(command) = text.trim().strip_prefix('/') {
            self.command(command);
            return;
        }
        self.scroll = 0;
        match self.client.run(text.clone()) {
            Ok(()) => {
                self.busy = true;
                self.timeline
                    .message(ChatMessage::User { content: text }, Some(transcript::now()));
            }
            Err(error) => self.error(error),
        }
    }
    fn command(&mut self, command: &str) {
        let command = command.trim();
        let (name, arg) = command
            .split_once(char::is_whitespace)
            .unwrap_or((command, ""));
        let arg = arg.trim();
        if !name.is_empty() {
            self.command_search.mark_used(name);
        }
        match name {
            "help" => self.open(Overlay::Help),
            "model" => {
                if arg.is_empty() {
                    self.open(Overlay::Models)
                } else {
                    self.configure(arg.into(), self.mode.clone())
                }
            }
            "mode" => {
                if arg.is_empty() {
                    self.open(Overlay::Modes)
                } else if modes::list_modes(&self.config)
                    .is_ok_and(|m| m.iter().any(|m| m.id == arg))
                {
                    self.configure(self.model.clone(), arg.into());
                } else {
                    self.error(format!("Unknown mode: {arg}"))
                }
            }
            "providers" | "keys" => self.open(Overlay::Providers),
            "sessions" => self.open(Overlay::Sessions),
            "resume" => {
                if arg.is_empty() {
                    self.open(Overlay::Sessions)
                } else {
                    self.resume(arg)
                }
            }
            "clear" => match self.client.clear() {
                Ok(()) => {
                    self.timeline = transcript::Timeline::default();
                    self.transcript_sync = Some(Vec::new());
                    self.busy = true;
                    self.scroll = 0;
                }
                Err(error) => self.error(error),
            },
            "compact" => {
                if let Err(error) = self.client.compact() {
                    self.error(error);
                } else {
                    self.notice("Context compacted to recent messages.".into());
                }
            }
            "fork" => {
                if let Err(error) = self.client.fork() {
                    self.error(error);
                }
            }
            "verbose" => self.verbose = !self.verbose,
            "theme" => {
                let theme = match arg {
                    "dark" => Some(Theme::Dark),
                    "light" => Some(Theme::Light),
                    _ => None,
                };
                if let Some(theme) = theme {
                    match config::save_theme(&self.env, theme) {
                        Ok(_) => self.reload(),
                        Err(error) => self.error(error),
                    }
                } else {
                    self.notice("Usage: /theme dark|light".into());
                }
            }
            "usage" => self.notice(self.usage_tracker.summary(&self.model, self.usage)),
            "init" => {
                self.submit("Analyze this repository and write a concise AGENTS.md at the workspace root. Include the project overview, how to build/run/test, code style and conventions, the key directories, and any gotchas. Keep it under 80 lines. Use write_file.".into());
            }
            "exit" | "quit" => self.quit = true,
            _ => self.error(format!("Unknown command /{name}. Type /help.")),
        }
    }
    fn resume(&mut self, id: &str) {
        match self.store().load(id) {
            Ok(session) => {
                let messages = session.messages.clone();
                match self.client.resume(session) {
                    Ok(()) => {
                        self.overlay = None;
                        self.scroll = 0;
                        self.transcript_sync = Some(messages);
                        self.busy = true;
                    }
                    Err(error) => self.error(error),
                }
            }
            Err(error) => self.error(error),
        }
    }
    fn completions(&self) -> Vec<String> {
        let input = &self.input.text;
        if let Some(query) = commands::slash_query(input) {
            self.command_search
                .filter(query)
                .iter()
                .map(|command| format!("/{}", command.name))
                .collect()
        } else if let Some((_, query)) = files::mention(&input[..self.input.cursor]) {
            files::matches(&self.files, query)
                .into_iter()
                .map(|p| format!("@{p}"))
                .collect()
        } else {
            vec![]
        }
    }
    fn key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if self.permission.is_some() {
            self.permission_key(key);
            return;
        }
        if self.overlay.is_some() {
            self.overlay_key(key);
            return;
        }
        if !self.busy && !ctrl && !alt && !key.modifiers.contains(KeyModifiers::SHIFT) {
            let completions = self.completions();
            if !completions.is_empty() {
                match key.code {
                    KeyCode::Up => {
                        self.completion =
                            (self.completion + completions.len() - 1) % completions.len();
                        return;
                    }
                    KeyCode::Down => {
                        self.completion = (self.completion + 1) % completions.len();
                        return;
                    }
                    KeyCode::Enter => {
                        if let Some(chosen) = completions.get(self.completion % completions.len()) {
                            if chosen.starts_with('/')
                                && commands::should_run_completion(&self.input.text)
                            {
                                self.submit(chosen.clone());
                                return;
                            }
                            if chosen.starts_with('/') {
                                self.input.set(format!("{chosen} "));
                                return;
                            }
                            if let Some(index) = self.input.text[..self.input.cursor].rfind('@') {
                                self.input
                                    .text
                                    .replace_range(index..self.input.cursor, &format!("{chosen} "));
                                self.input.cursor = index + chosen.len() + 1;
                                return;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        match key.code {
            KeyCode::Char('c') if ctrl => {
                if self.busy {
                    self.client.abort()
                } else if !self.input.text.is_empty() {
                    self.input.clear()
                } else {
                    self.quit = true
                }
            }
            KeyCode::Char('d') if ctrl => {
                if !self.busy && self.input.text.is_empty() {
                    self.quit = true
                }
            }
            KeyCode::Char('l') if ctrl => self.command("clear"),
            KeyCode::Char('p') if ctrl => {
                self.pause_after_tool = self.busy;
                self.notice(
                    if self.busy {
                        "Geçerli araç bittikten sonra duraklatılacak."
                    } else {
                        "Duraklatılacak çalışan bir işlem yok."
                    }
                    .into(),
                );
            }
            KeyCode::Char('d' | 'D') if alt => self.verbose = !self.verbose,
            KeyCode::Char('2') if alt => self.open(Overlay::Models),
            KeyCode::Char('3') if alt => self.open(Overlay::Sessions),
            KeyCode::Char('4') if alt => self.open(Overlay::Help),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_add(3),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_sub(3),
            KeyCode::Up if ctrl => self.scroll = self.scroll.saturating_add(3),
            KeyCode::Down if ctrl => self.scroll = self.scroll.saturating_sub(3),
            KeyCode::BackTab if !self.busy => {
                if let Ok(modes) = modes::list_modes(&self.config) {
                    let index = modes.iter().position(|m| m.id == self.mode).unwrap_or(0);
                    if let Some(next) = modes.get((index + 1) % modes.len()) {
                        self.configure(self.model.clone(), next.id.clone());
                    }
                }
            }
            _ if self.busy => {}
            KeyCode::Tab => {
                let matches = self.completions();
                if let Some(completion) = matches.get(self.completion % matches.len().max(1)) {
                    if completion.starts_with('/') {
                        self.input.set(format!("{completion} "));
                    } else if let Some(index) = self.input.text[..self.input.cursor].rfind('@') {
                        self.input
                            .text
                            .replace_range(index..self.input.cursor, &format!("{completion} "));
                        self.input.cursor = index + completion.len() + 1;
                    }
                }
                self.completion = 0;
            }
            KeyCode::Esc => {
                self.input.clear();
                self.completion = 0;
            }
            KeyCode::Enter
                if key
                    .modifiers
                    .intersects(KeyModifiers::SHIFT | KeyModifiers::ALT) =>
            {
                self.input.insert("\n")
            }
            KeyCode::Enter => {
                let text = self.input.text.clone();
                self.submit(text)
            }
            KeyCode::Up => {
                if !self.input.vertical(false) {
                    let index = self
                        .history_index
                        .unwrap_or(self.history.len())
                        .saturating_sub(1);
                    if let Some(text) = self.history.get(index) {
                        self.input.set(text.clone());
                        self.history_index = Some(index);
                    }
                }
            }
            KeyCode::Down => {
                if !self.input.vertical(true)
                    && let Some(index) = self.history_index
                {
                    if let Some(text) = self.history.get(index + 1) {
                        self.input.set(text.clone());
                        self.history_index = Some(index + 1);
                    } else {
                        self.input.clear();
                        self.history_index = None;
                    }
                }
            }
            _ => edit(&mut self.input, key),
        }
    }
    fn permission_key(&mut self, key: KeyEvent) {
        let Some(pending) = &self.permission else {
            return;
        };
        let rows = self.permission_ui.diff.row_count();
        match self.permission_ui.key(&pending.request, rows, key) {
            permission::Action::Review => {
                if let Err(error) = self.review() {
                    self.error(error);
                }
            }
            permission::Action::Answer(answer) => {
                if let Some(pending) = self.permission.take() {
                    let _ = pending.answer.send(answer);
                }
            }
            permission::Action::None => {}
        }
    }
    fn review(&mut self) -> Result<()> {
        let Some(pending) = &self.permission else {
            return Ok(());
        };
        let mut file = tempfile::Builder::new()
            .prefix("coded-review-")
            .suffix(".diff")
            .tempfile()
            .map_err(io_error)?;
        file.write_all(permission::review_body(&pending.request).as_bytes())
            .map_err(io_error)?;
        file.flush().map_err(io_error)?;
        let editor = self
            .env
            .get("VISUAL")
            .or_else(|| self.env.get("EDITOR"))
            .unwrap_or(if cfg!(windows) { "notepad" } else { "vi" });
        crossterm::terminal::disable_raw_mode().map_err(io_error)?;
        let _ = execute!(io::stdout(), crossterm::cursor::Show);
        let result = std::process::Command::new(editor).arg(file.path()).status();
        let _ = execute!(
            io::stdout(),
            crossterm::terminal::Clear(crossterm::terminal::ClearType::All)
        );
        crossterm::terminal::enable_raw_mode().map_err(io_error)?;
        self.force_redraw = true;
        result.map_err(io_error)?;
        Ok(())
    }
    fn overlay_items(&self) -> Vec<(String, String)> {
        match &self.overlay {
            Some(Overlay::Models) => self
                .models
                .iter()
                .filter(|m| {
                    format!("{} {} {}", m.provider, m.model.id, m.model.label)
                        .to_lowercase()
                        .contains(&self.query.text.to_lowercase())
                })
                .map(|m| {
                    (
                        format!("{}/{}", m.provider, m.model.id),
                        format!(
                            "{} · {}/{} · {}k ctx",
                            m.model.label,
                            m.provider,
                            m.model.id,
                            m.model.context_window / 1000
                        ),
                    )
                })
                .collect(),
            Some(Overlay::Modes) => modes::list_modes(&self.config)
                .unwrap_or_default()
                .iter()
                .map(|m| (m.id.clone(), format!("{} — {}", m.name, m.description)))
                .collect(),
            Some(Overlay::Sessions) => self
                .sessions
                .iter()
                .filter(|s| {
                    s.title
                        .to_lowercase()
                        .contains(&self.query.text.to_lowercase())
                })
                .map(|s| {
                    (
                        s.id.clone(),
                        format!("{} · {} · {}", s.title, s.mode, s.updated_at),
                    )
                })
                .collect(),
            Some(Overlay::Providers) => catalog::presets()
                .unwrap_or_default()
                .iter()
                .filter(|p| {
                    format!("{} {}", p.id, p.name)
                        .to_lowercase()
                        .contains(&self.query.text.to_lowercase())
                })
                .map(|p| {
                    let connected =
                        self.config.providers.get(&p.id).is_some_and(|c| {
                            catalog::is_connected(&p.id, c, std::slice::from_ref(p))
                        });
                    (
                        p.id.clone(),
                        format!(
                            "{} {} — {}",
                            if connected { "●" } else { "○" },
                            p.name,
                            p.description
                        ),
                    )
                })
                .collect(),
            _ => vec![],
        }
    }
    fn overlay_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Esc {
            self.overlay = None;
            return;
        }
        if let Some(Overlay::Provider {
            id,
            key: api_key,
            url,
            field,
        }) = &mut self.overlay
        {
            match key.code {
                KeyCode::Tab | KeyCode::BackTab => *field = 1 - *field,
                KeyCode::Enter => {
                    let id = id.clone();
                    let key = api_key.text.clone();
                    let url = url.text.clone();
                    let preset = catalog::presets()
                        .unwrap_or_default()
                        .into_iter()
                        .find(|p| p.id == id);
                    let setup = ProviderConfig {
                        api_key: (!key.is_empty()).then_some(key),
                        base_url: (!url.is_empty()).then_some(url),
                        protocol: preset.as_ref().map(|p| p.protocol.clone()),
                        enabled: Some(true),
                        ..Default::default()
                    };
                    match config::save_provider(&self.env, &id, &setup) {
                        Ok(_) => {
                            self.reload();
                            if let Some(model) = preset.and_then(|p| p.default_model) {
                                self.configure(format!("{id}/{model}"), self.mode.clone());
                            }
                            self.overlay = None;
                        }
                        Err(error) => self.error(error),
                    }
                }
                _ => {
                    if *field == 0 {
                        edit(api_key, key)
                    } else {
                        edit(url, key)
                    }
                }
            }
            return;
        }
        let items = self.overlay_items();
        match key.code {
            KeyCode::Up => self.selection = self.selection.saturating_sub(1),
            KeyCode::Down => {
                self.selection = (self.selection + 1).min(items.len().saturating_sub(1))
            }
            KeyCode::PageUp => self.selection = self.selection.saturating_sub(10),
            KeyCode::PageDown => {
                self.selection = (self.selection + 10).min(items.len().saturating_sub(1))
            }
            KeyCode::Char('d') if matches!(self.overlay, Some(Overlay::Providers)) => {
                if let Some((id, _)) = items.get(self.selection) {
                    match config::save_provider(
                        &self.env,
                        id,
                        &ProviderConfig {
                            enabled: Some(false),
                            ..Default::default()
                        },
                    ) {
                        Ok(_) => self.reload(),
                        Err(error) => self.error(error),
                    }
                }
            }
            KeyCode::Enter => {
                if let Some((id, _)) = items.get(self.selection) {
                    match &self.overlay {
                        Some(Overlay::Models) => {
                            self.configure(id.clone(), self.mode.clone());
                            self.overlay = None;
                        }
                        Some(Overlay::Modes) => {
                            self.configure(self.model.clone(), id.clone());
                            self.overlay = None;
                        }
                        Some(Overlay::Sessions) => self.resume(id),
                        Some(Overlay::Providers) => {
                            let preset = catalog::presets()
                                .unwrap_or_default()
                                .into_iter()
                                .find(|p| p.id == *id);
                            let url = self
                                .config
                                .providers
                                .get(id)
                                .and_then(|p| p.base_url.clone())
                                .or_else(|| preset.and_then(|p| p.base_url))
                                .unwrap_or_default();
                            let mut editor = Editor::default();
                            editor.set(url);
                            self.overlay = Some(Overlay::Provider {
                                id: id.clone(),
                                key: Editor::default(),
                                url: editor,
                                field: 0,
                            });
                        }
                        _ => {}
                    }
                }
            }
            _ => {
                edit(&mut self.query, key);
                self.selection = 0;
            }
        }
    }
}
fn edit(editor: &mut Editor, key: KeyEvent) {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    match key.code {
        KeyCode::Char('j') if ctrl => editor.insert("\n"),
        KeyCode::Char('a') if ctrl => editor.home(),
        KeyCode::Char('e') if ctrl => editor.end(),
        KeyCode::Char('w') if ctrl => editor.delete_word(),
        KeyCode::Char('u') if ctrl => editor.delete_start(),
        KeyCode::Char('k') if ctrl => editor.delete_end(),
        KeyCode::Left if alt || ctrl => editor.word_left(),
        KeyCode::Right if alt || ctrl => editor.word_right(),
        KeyCode::Left => editor.left(),
        KeyCode::Right => editor.right(),
        KeyCode::Home => editor.home(),
        KeyCode::End => editor.end(),
        KeyCode::Backspace => editor.backspace(),
        KeyCode::Delete => editor.delete(),
        KeyCode::Char(c) if !ctrl && !alt => editor.insert(&c.to_string()),
        _ => {}
    }
}
