use crate::{completion, markdown, prefs::PreferenceStore};
use coded_core::{
    agent::{AgentEvent, PendingPermission},
    catalog::{self, ModelInfo},
    client::{Client, ClientEvent, ClientOptions},
    config::{self, CodedConfig, ConfigEnvironment, ProviderConfig, Theme},
    model_client::ModelClient,
    modes, paths,
    session::SessionStore,
    types::{ChatMessage, PermissionAnswer, SessionMeta, Usage},
};
use eframe::egui::{self, Color32, RichText, Vec2};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq)]
enum Overlay {
    Settings,
    Models,
    Modes,
    Sessions,
    Help,
}
struct ProviderDraft {
    id: String,
    key: String,
    url: String,
    show_key: bool,
}
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel: Color32,
    hover: Color32,
    text: Color32,
    muted: Color32,
    faint: Color32,
    accent: Color32,
    border: Color32,
    success: Color32,
    error: Color32,
}
fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
impl Palette {
    fn dark() -> Self {
        Self {
            bg: rgb(0x0d1117),
            panel: rgb(0x141322),
            hover: rgb(0x30363d),
            text: rgb(0xece9f7),
            muted: rgb(0xa79fc4),
            faint: rgb(0x6f6788),
            accent: rgb(0xa78bfa),
            border: rgb(0x3a2f63),
            success: rgb(0x34d399),
            error: rgb(0xfb7185),
        }
    }
    fn light() -> Self {
        Self {
            bg: rgb(0xffffff),
            panel: rgb(0xf5f3ff),
            hover: rgb(0xe6eaef),
            text: rgb(0x1e1b2e),
            muted: rgb(0x5b5470),
            faint: rgb(0x8b849e),
            accent: rgb(0x7c3aed),
            border: rgb(0xddd6fe),
            success: rgb(0x059669),
            error: rgb(0xe11d48),
        }
    }
}
const COMMANDS: [(&str, &str); 15] = [
    ("help", "Show help"),
    ("mode", "Switch mode"),
    ("model", "Switch model"),
    ("providers", "Manage providers"),
    ("keys", "Manage API keys"),
    ("theme", "Change theme"),
    ("verbose", "Expand tool output"),
    ("clear", "Clear conversation"),
    ("compact", "Compact context"),
    ("init", "Write AGENTS.md"),
    ("sessions", "List sessions"),
    ("resume", "Resume session"),
    ("fork", "Fork session"),
    ("usage", "Show token usage"),
    ("exit", "Exit"),
];

pub struct CodedApp {
    #[cfg(feature = "capture")]
    capture: crate::capture::Capture,
    env: ConfigEnvironment,
    prefs: PreferenceStore,
    restore_window_size: bool,
    workspace: Option<PathBuf>,
    config: Option<CodedConfig>,
    client: Option<Client>,
    model_ref: String,
    mode_id: String,
    messages: Vec<ChatMessage>,
    usage: Usage,
    input: String,
    history: Vec<String>,
    history_index: Option<usize>,
    completion: usize,
    completion_dismissed: bool,
    focus_input: bool,
    streaming: Option<String>,
    running_tool: Option<String>,
    busy: bool,
    started: Instant,
    output_chars: usize,
    last_tool: Option<(String, u64)>,
    permission: Option<PendingPermission>,
    overlay: Option<Overlay>,
    errors: Vec<String>,
    notices: Vec<String>,
    models: Vec<ModelInfo>,
    model_client: Option<ModelClient>,
    model_search: String,
    sessions: Vec<SessionMeta>,
    settings_tab: usize,
    drafts: Vec<ProviderDraft>,
    verbose: bool,
    pause_after_tool: bool,
}
impl CodedApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        env: ConfigEnvironment,
        prefs: PreferenceStore,
        initial: Option<PathBuf>,
    ) -> Self {
        Self::initialize(&cc.egui_ctx, env, prefs, initial)
    }

    fn initialize(
        ctx: &egui::Context,
        env: ConfigEnvironment,
        prefs: PreferenceStore,
        initial: Option<PathBuf>,
    ) -> Self {
        crate::fonts::install(ctx);
        let mut app = Self {
            #[cfg(feature = "capture")]
            capture: crate::capture::Capture::default(),
            env,
            prefs,
            restore_window_size: true,
            workspace: None,
            config: None,
            client: None,
            model_ref: config::DEFAULT_MODEL.into(),
            mode_id: "build".into(),
            messages: vec![],
            usage: Usage::default(),
            input: String::new(),
            history: vec![],
            history_index: None,
            completion: 0,
            completion_dismissed: false,
            focus_input: true,
            streaming: None,
            running_tool: None,
            busy: false,
            started: Instant::now(),
            output_chars: 0,
            last_tool: None,
            permission: None,
            overlay: None,
            errors: vec![],
            notices: vec![],
            models: vec![],
            model_client: None,
            model_search: String::new(),
            sessions: vec![],
            settings_tab: 0,
            drafts: vec![],
            verbose: false,
            pause_after_tool: false,
        };
        if let Some(path) = initial {
            app.open_workspace(path);
        } else {
            app.reload_config();
        }
        app
    }
    fn palette(&self) -> Palette {
        if self.workspace.is_none()
            && !self
                .config
                .as_ref()
                .is_some_and(|c| c.ui.theme == Theme::Light)
        {
            return Palette {
                panel: rgb(0x161b22),
                text: rgb(0xe6edf3),
                muted: rgb(0x7d8590),
                faint: rgb(0x4d5560),
                accent: rgb(0x8b7cff),
                border: rgb(0x30363d),
                ..Palette::dark()
            };
        }
        if self
            .config
            .as_ref()
            .is_some_and(|c| c.ui.theme == Theme::Light)
        {
            Palette::light()
        } else {
            Palette::dark()
        }
    }
    fn error(&mut self, error: impl std::fmt::Display) {
        self.errors.push(error.to_string());
    }
    fn store(&self) -> Option<SessionStore> {
        self.workspace
            .as_ref()
            .map(|w| SessionStore::new(w.clone(), &self.env.config_dir()))
    }
    fn open_workspace(&mut self, path: PathBuf) {
        let path = paths::normalize_workspace(&path, &self.env.cwd);
        if !path.is_dir() {
            self.error("Workspace is not a directory.");
            return;
        }
        match config::load(&path, &self.env, None, false) {
            Ok(config) => {
                self.client.take();
                self.messages.clear();
                self.usage = Usage::default();
                self.errors.clear();
                self.notices.clear();
                self.streaming = None;
                self.permission = None;
                self.busy = false;
                self.model_ref = config.model.clone();
                self.mode_id = "build".into();
                match Client::spawn(ClientOptions {
                    workspace: path.clone(),
                    config_dir: self.env.config_dir(),
                    config: config.clone(),
                    model_ref: self.model_ref.clone(),
                    mode_id: self.mode_id.clone(),
                    resume: None,
                    yolo: false,
                }) {
                    Ok(client) => self.client = Some(client),
                    Err(error) => self.error(error),
                }
                self.config = Some(config);
                self.refresh_models();
                self.workspace = Some(path.clone());
                if let Err(error) = self.prefs.add_recent(path.to_string_lossy().into_owned()) {
                    self.error(error);
                }
                self.focus_input = true;
            }
            Err(error) => self.error(error),
        }
    }
    fn pick_workspace(&mut self, create: bool) {
        if self.busy {
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Select Workspace")
            .pick_folder()
        {
            if create {
                let file = path.join(".coded/config.json");
                if !file.exists()
                    && let Err(error) = coded_core::session::atomic_json(
                        &file,
                        &serde_json::json!({"$schema":"https://coded.dev/config.schema.json","permissions":{"allow":[],"deny":[]},"limits":{"maxSteps":40}}),
                        true,
                    )
                {
                    self.error(error);
                    return;
                }
            }
            self.open_workspace(path);
        }
    }
    fn poll(&mut self) {
        if let Some(client) = &self.model_client {
            match client.poll() {
                Ok(Some(models)) => self.models = models,
                Ok(None) => {}
                Err(error) => self.error(error),
            }
        }
        loop {
            let next = match self.client.as_mut() {
                Some(client) => client.poll(),
                None => return,
            };
            match next {
                Ok(Some(ClientEvent::Agent(event))) => match event {
                    AgentEvent::TurnStart => {
                        self.busy = true;
                        self.started = Instant::now();
                        self.output_chars = 0;
                    }
                    AgentEvent::AssistantStart => self.streaming = Some(String::new()),
                    AgentEvent::Text { delta } => {
                        self.output_chars += delta.encode_utf16().count();
                        self.streaming.get_or_insert_default().push_str(&delta);
                    }
                    AgentEvent::AssistantEnd { message } => {
                        self.streaming = None;
                        self.messages.push(message);
                    }
                    AgentEvent::ToolStart { call } => {
                        self.running_tool = Some(summarize(&call.name, &call.input))
                    }
                    AgentEvent::ToolEnd { call, result } => {
                        let summary = summarize(&call.name, &call.input);
                        if let Some(ms) = result
                            .metadata
                            .as_ref()
                            .and_then(|m| m.get("durationMs"))
                            .and_then(serde_json::Value::as_u64)
                        {
                            self.last_tool = Some((summary, ms));
                        }
                        self.running_tool = None;
                        self.messages.push(ChatMessage::Tool { result });
                        if self.pause_after_tool {
                            self.pause_after_tool = false;
                            if let Some(client) = &self.client {
                                client.abort();
                            }
                        }
                    }
                    AgentEvent::TurnEnd { usage } => self.usage = usage,
                    AgentEvent::Error { error } => self.error(error.message),
                },
                Ok(Some(ClientEvent::Permission(permission))) => self.permission = Some(permission),
                Ok(Some(ClientEvent::TurnFinished)) => {
                    self.busy = false;
                }
                Ok(Some(ClientEvent::Ready(snapshot))) => {
                    self.messages = snapshot.messages;
                    self.usage = snapshot.usage;
                    self.model_ref = snapshot.model_ref;
                    self.mode_id = snapshot.mode_id;
                    self.busy = self.client.as_ref().is_some_and(Client::is_running);
                    self.streaming = None;
                    self.running_tool = None;
                    self.permission = None;
                    self.focus_input = true;
                }
                Ok(Some(ClientEvent::Failed(error))) => {
                    self.error(error.message);
                    self.busy = false;
                    self.streaming = None;
                    self.permission = None;
                }
                Ok(None) => break,
                Err(error) => {
                    self.error(error);
                    self.client = None;
                    self.busy = false;
                    break;
                }
            }
        }
    }
    fn configure(&mut self, model: String, mode: String) {
        if let (Some(client), Some(config)) = (&self.client, &self.config)
            && let Err(error) = client.configure(config.clone(), model, mode)
        {
            self.error(error);
        }
    }
    fn reload_config(&mut self) {
        let loaded = match &self.workspace {
            Some(workspace) => config::load(workspace, &self.env, None, false),
            None => config::load_global(&self.env),
        };
        match loaded {
            Ok(config) => {
                self.config = Some(config);
                if self.workspace.is_some() {
                    self.configure(self.model_ref.clone(), self.mode_id.clone());
                    self.refresh_models();
                }
            }
            Err(error) => self.error(error),
        }
    }
    fn refresh_models(&mut self) {
        let Some(config) = self.config.clone() else {
            return;
        };
        match catalog::list_models(&config.providers, true) {
            Ok(models) => self.models = models,
            Err(error) => self.error(error),
        }
        if self.model_client.is_none() {
            match ModelClient::spawn() {
                Ok(client) => self.model_client = Some(client),
                Err(error) => {
                    self.error(error);
                    return;
                }
            }
        }
        if let Some(client) = &self.model_client
            && let Err(error) = client.refresh(config, true)
        {
            self.error(error);
        }
    }
    fn open_overlay(&mut self, overlay: Overlay) {
        if self.busy && overlay != Overlay::Help {
            return;
        }
        match overlay {
            Overlay::Models => {
                self.model_search.clear();
                self.refresh_models();
            }
            Overlay::Sessions => {
                if let Some(store) = self.store() {
                    match store.list() {
                        Ok(sessions) => self.sessions = sessions,
                        Err(error) => self.error(error),
                    }
                }
            }
            Overlay::Settings => {
                self.drafts = catalog::presets()
                    .unwrap_or_default()
                    .iter()
                    .map(|p| {
                        let config = self.config.as_ref().and_then(|c| c.providers.get(&p.id));
                        ProviderDraft {
                            id: p.id.clone(),
                            key: String::new(),
                            url: config
                                .and_then(|c| c.base_url.clone())
                                .or(p.base_url.clone())
                                .unwrap_or_default(),
                            show_key: false,
                        }
                    })
                    .collect();
            }
            _ => {}
        }
        self.overlay = Some(overlay);
    }
    fn send(&mut self, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        let text = self.input.trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        self.completion = 0;
        self.completion_dismissed = false;
        self.history.push(text.clone());
        if self.history.len() > 100 {
            self.history.remove(0);
        }
        self.history_index = None;
        if text.starts_with('/') {
            self.command(&text, ctx);
            return;
        }
        self.run_prompt(text);
    }
    fn run_prompt(&mut self, text: String) {
        if let Some(client) = &mut self.client {
            match client.run(text.clone()) {
                Ok(()) => {
                    self.busy = true;
                    self.started = Instant::now();
                    self.output_chars = 0;
                    self.messages.push(ChatMessage::User { content: text });
                }
                Err(error) => self.error(error),
            }
        } else {
            self.error("Open a workspace and configure a provider first.");
        }
    }
    fn command(&mut self, text: &str, ctx: &egui::Context) {
        let mut words = text[1..].split_whitespace();
        let name = words.next().unwrap_or("");
        let arg = words.collect::<Vec<_>>().join(" ");
        match name{
            "help"=>self.open_overlay(Overlay::Help),"keys"|"providers"=>self.open_overlay(Overlay::Settings),
            "model"=>{if arg.is_empty(){self.open_overlay(Overlay::Models)}else{self.configure(arg,self.mode_id.clone())}},
            "mode"=>{if arg.is_empty(){self.open_overlay(Overlay::Modes)}else if self.config.as_ref().and_then(|c|modes::list_modes(c).ok()).is_some_and(|m|m.iter().any(|m|m.id==arg)){self.configure(self.model_ref.clone(),arg)}else{self.error(format!("Unknown mode: {arg}"))}},
            "sessions"=>self.open_overlay(Overlay::Sessions),"resume"=>{if arg.is_empty(){self.open_overlay(Overlay::Sessions)}else{self.resume(&arg)}},
            "clear"=>{if let Some(client)=&self.client && let Err(error)=client.clear(){self.error(error);}self.errors.clear();self.notices.clear();},
            "compact"=>{if let Some(client)=&self.client && let Err(error)=client.compact(){self.error(error);}self.notices.push("Context compacted to recent messages.".into());},
            "fork"=>{if let Some(client)=&self.client && let Err(error)=client.fork(){self.error(error);}},
            "verbose"=>self.verbose = !self.verbose,
            "theme"=>match arg.as_str(){"dark"=>self.set_theme(Theme::Dark),"light"=>self.set_theme(Theme::Light),_=>self.error("Usage: /theme dark|light")},
            "usage"=>self.notices.push(format!("{} input · {} output tokens",self.usage.input_tokens.unwrap_or(0),self.usage.output_tokens.unwrap_or(0))),
            "init"=>self.run_prompt("Analyze this repository and write a concise AGENTS.md at the workspace root. Include the project overview, how to build/run/test, code style and conventions, the key directories, and any gotchas. Keep it under 80 lines. Use write_file.".into()),
            "exit"|"quit"=>ctx.send_viewport_cmd(egui::ViewportCommand::Close),""=>{},_=>self.error(format!("Unknown command /{name}. Type /help.")),
        }
    }
    fn resume(&mut self, id: &str) {
        if let (Some(store), Some(client)) = (self.store(), &self.client) {
            match store.load(id) {
                Ok(data) => {
                    if let Err(error) = client.resume(data) {
                        self.error(error);
                    } else {
                        self.overlay = None;
                    }
                }
                Err(error) => self.error(error),
            }
        }
    }
    fn set_theme(&mut self, theme: Theme) {
        match config::save_theme(&self.env, theme) {
            Ok(_) => self.reload_config(),
            Err(error) => self.error(error),
        }
    }
    fn style(&self, ctx: &egui::Context) {
        let p = self.palette();
        let light = self
            .config
            .as_ref()
            .is_some_and(|c| c.ui.theme == Theme::Light);
        let mut visuals = if light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.override_text_color = Some(p.text);
        visuals.panel_fill = p.bg;
        visuals.window_fill = p.panel;
        visuals.extreme_bg_color = p.bg;
        visuals.faint_bg_color = p.panel;
        visuals.selection.bg_fill = p.accent.gamma_multiply(0.35);
        visuals.selection.stroke = egui::Stroke::new(1.0, p.accent);
        visuals.widgets.noninteractive.bg_fill = p.panel;
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border);
        visuals.widgets.inactive.bg_fill = p.bg;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, p.border);
        visuals.widgets.hovered.bg_fill = p.hover;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, p.accent);
        visuals.widgets.active.bg_fill = p.hover;
        ctx.set_visuals(visuals);
        ctx.global_style_mut(|style| {
            style.spacing.item_spacing = Vec2::new(8.0, 8.0);
            style.spacing.button_padding = Vec2::new(16.0, 8.0);
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        });
    }
    fn welcome(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let recents_count = self.prefs.data.recent_workspaces.len().min(5);
        let content_height = 462.0
            + if recents_count > 0 {
                84.0 + recents_count as f32 * 56.0
            } else {
                0.0
            };
        let space = ((ui.available_height() - content_height) / 2.0).max(20.0);
        ui.add_space(space);
        ui.vertical_centered(|ui| {
            ui.set_max_width(480.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
            let painter = ui.painter();
            let center = rect.center();
            let points = [
                (-28.0, -10.0),
                (0.0, -24.0),
                (28.0, -10.0),
                (0.0, 4.0),
                (-28.0, -10.0),
            ];
            painter.add(egui::Shape::line(
                points
                    .iter()
                    .map(|(x, y)| center + Vec2::new(*x, *y))
                    .collect(),
                egui::Stroke::new(3.0, p.accent),
            ));
            for y in [4.0, 18.0] {
                painter.add(egui::Shape::line(
                    vec![
                        center + Vec2::new(-28.0, y),
                        center + Vec2::new(0.0, y + 14.0),
                        center + Vec2::new(28.0, y),
                    ],
                    egui::Stroke::new(3.0, p.accent),
                ));
            }
            ui.add_space(24.0);
            ui.label(
                RichText::new("Coded")
                    .size(36.0)
                    .family(egui::FontFamily::Name("coded-bold".into())),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new("An AI coding agent for your terminal and desktop")
                    .size(16.0)
                    .color(p.muted),
            );
            ui.add_space(40.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.add_space(((ui.available_width() - 392.0) / 2.0).max(0.0));
                if ui
                    .add_sized(
                        [210.0, 44.0],
                        egui::Button::new(RichText::new("＋  Open Workspace").color(p.bg))
                            .fill(p.accent),
                    )
                    .clicked()
                {
                    self.pick_workspace(false);
                }
                if ui
                    .add_sized([166.0, 44.0], egui::Button::new("▤  New Project"))
                    .clicked()
                {
                    self.pick_workspace(true);
                }
            });
            let recents = self
                .prefs
                .data
                .recent_workspaces
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>();
            if !recents.is_empty() {
                ui.add_space(36.0);
                ui.label(RichText::new("RECENT WORKSPACES").color(p.muted));
                for recent in recents {
                    let name = PathBuf::from(&recent)
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    if ui
                        .add_sized(
                            [440.0, 48.0],
                            egui::Button::new(format!("{name}\n{recent}")),
                        )
                        .clicked()
                    {
                        self.open_workspace(PathBuf::from(recent));
                    }
                }
            }
            ui.add_space(48.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(RichText::new("QUICK START").size(14.0).color(p.muted));
                ui.add_space(12.0);
                egui::Grid::new("welcome-keys")
                    .num_columns(2)
                    .min_col_width(232.0)
                    .show(ui, |ui| {
                        for (key, label) in [
                            ("Ctrl+N", "New workspace"),
                            ("Ctrl+O", "Open workspace"),
                            ("Ctrl+,", "Settings"),
                            ("/", "Commands in chat"),
                        ] {
                            ui.label(format!("{key}   {label}"));
                            if key == "Ctrl+O" || key == "/" {
                                ui.end_row();
                            }
                        }
                    });
            });
            for error in &self.errors {
                ui.colored_label(p.error, error);
            }
        });
    }
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        egui::Panel::left("sidebar")
            .exact_size(280.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.panel).inner_margin(16.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Coded")
                            .size(16.0)
                            .family(egui::FontFamily::Name("coded-bold".into()))
                            .color(p.accent),
                    );
                    if ui
                        .add_enabled(!self.busy, egui::Button::new("＋"))
                        .on_hover_text("New Workspace")
                        .clicked()
                    {
                        self.pick_workspace(false);
                    }
                });
                ui.separator();
                if let Some(workspace) = &self.workspace {
                    ui.label(
                        RichText::new(
                            workspace
                                .file_name()
                                .map(|s| s.to_string_lossy())
                                .unwrap_or_default(),
                        )
                        .family(egui::FontFamily::Name("coded-bold".into())),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(workspace.to_string_lossy())
                                .size(11.0)
                                .monospace()
                                .color(p.faint),
                        )
                        .truncate(),
                    );
                }
                ui.add_space(16.0);
                ui.separator();
                ui.label(RichText::new("MODEL").size(12.0).color(p.faint));
                if ui
                    .add_enabled(
                        !self.busy,
                        egui::Button::new(RichText::new(&self.model_ref).size(12.0).monospace()),
                    )
                    .clicked()
                {
                    self.open_overlay(Overlay::Models);
                }
                ui.label(RichText::new("MODE").size(12.0).color(p.faint));
                if ui
                    .add_enabled(!self.busy, egui::Button::new(&self.mode_id))
                    .clicked()
                {
                    self.open_overlay(Overlay::Modes);
                }
                ui.add_space(16.0);
                ui.separator();
                if ui
                    .add_enabled(!self.busy, egui::Button::new("♧  Sessions").frame(false))
                    .clicked()
                {
                    self.open_overlay(Overlay::Sessions);
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("⚙  Settings").frame(false))
                    .clicked()
                {
                    self.open_overlay(Overlay::Settings);
                }
            });
    }
    fn composer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.palette();
        egui::Panel::bottom("composer")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(20, 16)),
            )
            .show(ui, |ui| {
                let input_id = egui::Id::unique("composer-input");
                let focused = ctx.memory(|memory| memory.has_focus(input_id));
                let cursor = egui::TextEdit::load_state(ctx, input_id)
                    .and_then(|state| state.cursor.char_range())
                    .map_or_else(
                        || self.input.chars().count(),
                        |range| range.primary.index.into(),
                    );
                let matched = completion::at(&self.input, cursor);
                let mut completions = if self.completion_dismissed {
                    vec![]
                } else {
                    matched
                        .as_ref()
                        .map_or_else(Vec::new, |m| m.choices.clone())
                };
                if focused
                    && !completions.is_empty()
                    && self.overlay.is_none()
                    && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                {
                    self.completion_dismissed = true;
                    completions.clear();
                }
                let mut completed = false;
                if !completions.is_empty() && !self.busy && self.overlay.is_none() {
                    self.completion = self.completion.min(completions.len() - 1);
                    if focused
                        && ctx.input_mut(|i| {
                            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                        })
                    {
                        self.completion = (self.completion + 1) % completions.len();
                    }
                    if focused
                        && ctx
                            .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp))
                    {
                        self.completion =
                            (self.completion + completions.len() - 1) % completions.len();
                    }
                    let choose = focused
                        && ctx.input_mut(|i| {
                            i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)
                                || i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                        });
                    for (i, (name, detail)) in completions.iter().enumerate() {
                        if ui
                            .selectable_label(i == self.completion, format!("/{name}     {detail}"))
                            .clicked()
                            || (choose && i == self.completion)
                        {
                            if let Some(matched) = &matched {
                                let cursor =
                                    completion::apply(&mut self.input, matched.range.clone(), name);
                                if let Some(mut state) = egui::TextEdit::load_state(ctx, input_id) {
                                    state.cursor.set_char_range(Some(
                                        egui::text::CCursorRange::one(egui::text::CCursor::new(
                                            cursor,
                                        )),
                                    ));
                                    state.store(ctx, input_id);
                                }
                            }
                            self.completion_dismissed = true;
                            completed = true;
                            self.focus_input = true;
                        }
                    }
                }
                let mut submit = false;
                if focused
                    && !self.busy
                    && self.permission.is_none()
                    && self.overlay.is_none()
                    && !completed
                    && completions.is_empty()
                {
                    // Route submit before TextEdit inserts a newline at the caret.
                    // Shift+Enter remains a normal multiline editing operation.
                    let mut append_newline = false;
                    ctx.input_mut(|input| {
                        input.events.retain(|event| {
                            if let egui::Event::Key {
                                key: egui::Key::Enter,
                                pressed: true,
                                modifiers,
                                ..
                            } = event
                            {
                                if modifiers.ctrl || modifiers.mac_cmd {
                                    append_newline = true;
                                    return false;
                                }
                                if !modifiers.shift {
                                    submit = true;
                                    return false;
                                }
                            }
                            true
                        })
                    });
                    if append_newline {
                        self.input.push('\n');
                        if let Some(mut state) = egui::TextEdit::load_state(ctx, input_id) {
                            state
                                .cursor
                                .set_char_range(Some(egui::text::CCursorRange::one(
                                    egui::text::CCursor::new(self.input.chars().count()),
                                )));
                            state.store(ctx, input_id);
                        }
                    }
                }
                let response = ui.add_enabled(
                    !self.busy && self.permission.is_none() && self.overlay.is_none(),
                    egui::TextEdit::multiline(&mut self.input)
                        .id(input_id)
                        .event_filter(egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            escape: true,
                            tab: !completions.is_empty(),
                        })
                        .hint_text(if self.permission.is_some() {
                            "Waiting for permission..."
                        } else {
                            "Describe a change, ask about the code, or type / for commands"
                        })
                        .desired_width(f32::INFINITY)
                        .desired_rows(2),
                );
                if response.changed() {
                    self.completion = 0;
                    self.completion_dismissed = false;
                    ctx.request_repaint();
                }
                if self.focus_input && self.overlay.is_none() && !self.busy {
                    response.request_focus();
                    self.focus_input = false;
                }
                if response.has_focus() && !completed && completions.is_empty() {
                    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp))
                        && !self.history.is_empty()
                    {
                        let index = self
                            .history_index
                            .unwrap_or(self.history.len())
                            .saturating_sub(1);
                        self.history_index = Some(index);
                        self.input = self.history[index].clone();
                    }
                    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown))
                        && let Some(index) = self.history_index
                    {
                        let next = index + 1;
                        if next < self.history.len() {
                            self.history_index = Some(next);
                            self.input = self.history[next].clone();
                        } else {
                            self.history_index = None;
                            self.input.clear();
                        }
                    }
                }
                if submit {
                    self.send(ctx);
                }
            });
    }
    fn status(&self, ui: &mut egui::Ui) {
        let p = self.palette();
        egui::Panel::bottom("status")
            .exact_size(40.0)
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        if self.mode_id == "plan" {
                            p.accent
                        } else {
                            p.success
                        },
                        &self.mode_id,
                    );
                    ui.label(
                        RichText::new(&self.model_ref)
                            .size(11.0)
                            .monospace()
                            .color(p.muted),
                    );
                    ui.separator();
                    let state = if self.permission.is_some() {
                        "Waiting for approval"
                    } else if self.running_tool.is_some() {
                        "Running tool"
                    } else if self.streaming.is_some() {
                        "Streaming"
                    } else if self.busy {
                        "Thinking..."
                    } else {
                        "Ready"
                    };
                    ui.colored_label(
                        if self.busy { p.accent } else { p.success },
                        format!("● {state}"),
                    );
                    if self.busy
                        && self.output_chars > 0
                        && self.started.elapsed().as_secs_f64() > 0.4
                    {
                        ui.label(format!(
                            "{:.0} tok/s",
                            self.output_chars as f64 / 4.0 / self.started.elapsed().as_secs_f64()
                        ));
                    }
                    let total = self.usage.input_tokens.unwrap_or(0)
                        + self.usage.output_tokens.unwrap_or(0);
                    if total > 0 {
                        let budget = self
                            .config
                            .as_ref()
                            .map(|c| c.limits.context_tokens)
                            .unwrap_or(128_000);
                        ui.label(
                            RichText::new(format!(
                                "{} in · {} out · ctx {total}/{budget}",
                                self.usage.input_tokens.unwrap_or(0),
                                self.usage.output_tokens.unwrap_or(0)
                            ))
                            .size(11.0)
                            .color(p.faint),
                        );
                    }
                });
            });
    }
    fn transcript(&self, ui: &mut egui::Ui) {
        let p = self.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(20.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("transcript")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(24.0);
                            ui.label(
                                RichText::new("Coded")
                                    .size(24.0)
                                    .family(egui::FontFamily::Name("coded-bold".into()))
                                    .color(p.accent),
                            );
                            if let Some(workspace) = &self.workspace {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {} · v0.1.0",
                                        workspace.display(),
                                        self.model_ref
                                    ))
                                    .size(12.0)
                                    .monospace()
                                    .color(p.faint),
                                );
                            }
                            ui.add_space(24.0);
                        });
                        ui.separator();
                        ui.add_space(8.0);
                        for message in &self.messages {
                            match message {
                                ChatMessage::User { content }
                                | ChatMessage::Assistant { content, .. }
                                    if !content.trim().is_empty() =>
                                {
                                    let user = matches!(message, ChatMessage::User { .. });
                                    egui::Frame::new()
                                        .fill(if user { p.panel } else { Color32::TRANSPARENT })
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            if user { p.border } else { Color32::TRANSPARENT },
                                        ))
                                        .corner_radius(8)
                                        .inner_margin(egui::Margin::symmetric(14, 10))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                RichText::new(if user {
                                                    "You"
                                                } else {
                                                    "Assistant"
                                                })
                                                .size(12.0)
                                                .family(egui::FontFamily::Name("coded-bold".into()))
                                                .color(if user { p.success } else { p.accent }),
                                            );
                                            markdown::show(ui, content, p.text, p.accent, p.bg);
                                        });
                                    ui.add_space(8.0);
                                }
                                ChatMessage::Tool { result } => {
                                    let error = result.is_error == Some(true);
                                    egui::Frame::new()
                                        .fill(p.panel)
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            if error { p.error } else { p.border },
                                        ))
                                        .corner_radius(8)
                                        .inner_margin(egui::Margin::symmetric(16, 12))
                                        .show(ui, |ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new(&result.name)
                                                        .monospace()
                                                        .size(12.0)
                                                        .color(p.accent),
                                                );
                                                if let Some(ms) = result
                                                    .metadata
                                                    .as_ref()
                                                    .and_then(|m| m.get("durationMs"))
                                                    .and_then(serde_json::Value::as_u64)
                                                {
                                                    ui.label(format!("{ms}ms"));
                                                }
                                                ui.colored_label(
                                                    if error { p.error } else { p.success },
                                                    if error { "✗" } else { "✓" },
                                                );
                                            });
                                            if let Some(diff) = result
                                                .metadata
                                                .as_ref()
                                                .and_then(|m| m.get("diff"))
                                                .and_then(serde_json::Value::as_str)
                                            {
                                                for line in diff.lines().take(60) {
                                                    ui.label(
                                                        RichText::new(line)
                                                            .monospace()
                                                            .size(11.0)
                                                            .color(if line.starts_with('+') {
                                                                p.success
                                                            } else if line.starts_with('-') {
                                                                p.error
                                                            } else {
                                                                p.muted
                                                            }),
                                                    );
                                                }
                                            } else {
                                                let limit = if self.verbose { 300 } else { 8 };
                                                ui.label(
                                                    RichText::new(
                                                        result
                                                            .content
                                                            .lines()
                                                            .take(limit)
                                                            .collect::<Vec<_>>()
                                                            .join("\n"),
                                                    )
                                                    .monospace()
                                                    .size(11.0)
                                                    .color(p.muted),
                                                );
                                                if result.content.lines().count() > 8 {
                                                    ui.collapsing(
                                                        format!(
                                                            "Show {} more lines",
                                                            result.content.lines().count() - 8
                                                        ),
                                                        |ui| {
                                                            ui.label(
                                                                RichText::new(
                                                                    result
                                                                        .content
                                                                        .lines()
                                                                        .skip(8)
                                                                        .take(292)
                                                                        .collect::<Vec<_>>()
                                                                        .join("\n"),
                                                                )
                                                                .monospace()
                                                                .size(11.0),
                                                            );
                                                        },
                                                    );
                                                }
                                            }
                                        });
                                    ui.add_space(8.0);
                                }
                                _ => {}
                            }
                        }
                        if let Some(stream) = &self.streaming {
                            markdown::show(ui, &format!("{stream}▌"), p.text, p.accent, p.bg);
                        }
                        if let Some(tool) = &self.running_tool {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(tool);
                            });
                        } else if self.busy && self.streaming.is_none() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Thinking...");
                            });
                        }
                        for notice in &self.notices {
                            ui.colored_label(p.muted, notice);
                        }
                        for error in &self.errors {
                            egui::Frame::new()
                                .stroke(egui::Stroke::new(1.0, p.error))
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.colored_label(p.error, error);
                                });
                        }
                    });
            });
    }
    fn overlays(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        if let Some(pending) = &self.permission {
            let request = pending.request.clone();
            let mut answer = None;
            show_modal(
                ctx,
                egui::Id::unique("tool-permission"),
                "Permission Required",
                |ui| {
                    ui.set_width((ctx.content_rect().width() - 64.0).clamp(200.0, 600.0));
                    ui.heading("Permission Required");
                    ui.separator();
                    ui.label(
                        RichText::new(&request.tool)
                            .family(egui::FontFamily::Name("coded-bold".into()))
                            .monospace()
                            .color(p.accent),
                    );
                    ui.label(&request.summary);
                    if let Some(reason) = &request.reason {
                        ui.label(format!("Reason: {reason}"));
                    }
                    if let Some(warning) = &request.warning {
                        ui.colored_label(p.error, warning);
                    }
                    if let Some(diff) = &request.diff {
                        egui::ScrollArea::vertical()
                            .max_height(300.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new(diff).monospace().size(11.0));
                            });
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Deny").clicked() {
                            answer = Some(PermissionAnswer::Deny);
                        }
                        if ui.button("Allow Once").clicked() {
                            answer = Some(PermissionAnswer::Allow);
                        }
                        if request.category != coded_core::types::PermissionCategory::Shell
                            && ui.button("Always Allow").clicked()
                        {
                            answer = Some(PermissionAnswer::Always);
                        }
                    });
                },
            );
            if let Some(answer) = answer
                && let Some(pending) = self.permission.take()
            {
                let _ = pending.answer.send(answer);
            }
            return;
        }
        let Some(overlay) = self.overlay else {
            return;
        };
        let mut open = true;
        let title = match overlay {
            Overlay::Settings => "Ayarlar",
            Overlay::Models => "Model Seç",
            Overlay::Modes => "Select Mode",
            Overlay::Sessions => "Sessions",
            Overlay::Help => "Help",
        };
        let response = show_modal(ctx, egui::Id::unique("workspace-overlay"), title, |ui| {
            ui.set_width((ctx.content_rect().width() - 64.0).clamp(
                200.0,
                if overlay == Overlay::Sessions {
                    680.0
                } else {
                    600.0
                },
            ));
            ui.horizontal(|ui| {
                ui.heading(title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("×").on_hover_text("Close").clicked() {
                        open = false;
                    }
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height()-140.0).max(100.0)).show(ui,|ui|{match overlay{
                Overlay::Help=>{for (command,description) in COMMANDS{ui.label(format!("/{command}   {description}"));}ui.separator();ui.label("Enter Send · Shift+Enter New line · Esc Close · Ctrl+C Stop");},
                Overlay::Models=>{ui.add(egui::TextEdit::singleline(&mut self.model_search).hint_text("Model ara... (ID, isim veya sağlayıcı)").desired_width(f32::INFINITY));let query=self.model_search.to_lowercase();let models=self.models.iter().filter(|m|format!("{} {} {}",m.provider,m.model.id,m.model.label).to_lowercase().contains(&query)).cloned().collect::<Vec<_>>();if self.models.is_empty(){ui.label("Bağlı sağlayıcı yok. Ayarlar → Sağlayıcılar menüsünden bir sağlayıcı bağlayın.");}for model in models{let reference=format!("{}/{}",model.provider,model.model.id);if ui.selectable_label(reference==self.model_ref,format!("{}{}\n{} · {}k ctx",model.model.label,if model.model.recommended==Some(true){" ★"}else{""},reference,model.model.context_window/1000)).clicked(){self.configure(reference,self.mode_id.clone());self.overlay=None;}}},
                Overlay::Modes=>{if let Some(config)=&self.config{let modes=modes::list_modes(config).unwrap_or_default();for mode in modes{if ui.selectable_label(mode.id==self.mode_id,format!("{}\n{}",mode.name,mode.description)).clicked(){self.configure(self.model_ref.clone(),mode.id);self.overlay=None;}}}},
                Overlay::Sessions=>{let sessions=self.sessions.clone();if sessions.is_empty(){ui.label("No sessions yet");}for session in sessions{if ui.button(format!("{}\n{} · {} · {}",session.title,session.updated_at,session.mode,session.model)).clicked(){self.resume(&session.id);}}},
                Overlay::Settings=>self.settings(ui),
            }});
        });
        if !open || response.should_close() {
            self.overlay = None;
            self.focus_input = true;
        }
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, label) in ["Sağlayıcılar", "Görünüm", "Gelişmiş"].iter().enumerate() {
                if ui
                    .selectable_label(self.settings_tab == i, *label)
                    .clicked()
                {
                    self.settings_tab = i;
                }
            }
        });
        ui.separator();
        if self.settings_tab == 1 {
            ui.label("Tema");
            ui.horizontal(|ui| {
                if ui.button("Dark").clicked() {
                    self.set_theme(Theme::Dark);
                }
                if ui.button("Light").clicked() {
                    self.set_theme(Theme::Light);
                }
            });
            return;
        }
        if self.settings_tab == 2 {
            ui.label("Yapılandırma dizini");
            ui.monospace(self.env.config_dir().display().to_string());
            ui.label("API anahtarları genel yapılandırma dosyasında 0600 izinleriyle saklanır.");
            return;
        }
        let presets = catalog::presets().unwrap_or_default();
        let mut action = None;
        for draft in &mut self.drafts {
            let Some(preset) = presets.iter().find(|p| p.id == draft.id) else {
                continue;
            };
            let provider = self
                .config
                .as_ref()
                .and_then(|c| c.providers.get(&draft.id));
            let connected = provider.is_some_and(|p| catalog::is_connected(&draft.id, p, &presets));
            ui.push_id(&draft.id, |ui| {
                ui.heading(&preset.name);
                ui.label(&preset.description);
                ui.label(if connected {
                    "● Bağlı"
                } else {
                    "○ Bağlı değil"
                });
                if !preset.local {
                    ui.label("API Anahtarı");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut draft.key)
                                .password(!draft.show_key)
                                .hint_text(preset.env.as_deref().unwrap_or("API anahtarı girin")),
                        );
                        if ui
                            .button(if draft.show_key { "Gizle" } else { "Göster" })
                            .clicked()
                        {
                            draft.show_key = !draft.show_key;
                        }
                    });
                    if let Some(url) = &preset.console {
                        ui.hyperlink_to("Anahtar al", url);
                    }
                }
                ui.label("Sunucu Adresi (Base URL)");
                ui.add(egui::TextEdit::singleline(&mut draft.url).desired_width(f32::INFINITY));
                if connected {
                    if ui.button("Bağlantıyı Kes").clicked() {
                        action = Some((
                            draft.id.clone(),
                            ProviderConfig {
                                enabled: Some(false),
                                ..Default::default()
                            },
                        ));
                    }
                } else if ui
                    .add_enabled(
                        preset.local
                            || !draft.key.is_empty()
                            || provider.is_some_and(|p| p.api_key.is_some()),
                        egui::Button::new(if preset.local {
                            "Yerel Sunucuyu Etkinleştir"
                        } else {
                            "Bağla"
                        }),
                    )
                    .clicked()
                {
                    action = Some((
                        draft.id.clone(),
                        ProviderConfig {
                            api_key: (!draft.key.is_empty()).then(|| draft.key.clone()),
                            base_url: (!draft.url.is_empty()).then(|| draft.url.clone()),
                            protocol: Some(preset.protocol.clone()),
                            enabled: Some(true),
                            ..Default::default()
                        },
                    ));
                }
                ui.add_space(16.0);
                ui.separator();
            });
        }
        if let Some((id, setup)) = action {
            match config::save_provider(&self.env, &id, &setup) {
                Ok(_) => {
                    self.reload_config();
                    self.open_overlay(Overlay::Settings);
                }
                Err(error) => self.error(error),
            }
        }
    }
}
impl eframe::App for CodedApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(client) = &self.client {
            client.abort();
        }
        // Native Quit can bypass the UI's Close event. Save the last observed
        // geometry here for both Quit and window-close shutdown paths.
        if let Err(error) = self.prefs.save() {
            eprintln!("Could not save desktop window state: {error}");
        }
    }

    #[cfg(feature = "capture")]
    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        self.capture.trace_accessibility(output, &self.env);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let viewport = ctx.input(|i| i.viewport().clone());
        if self.restore_window_size {
            if viewport.maximized == Some(true) || viewport.fullscreen == Some(true) {
                self.restore_window_size = false;
            } else if let Some(size) = self.prefs.data.window_state.restored_inner_size(&viewport) {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                self.restore_window_size = false;
                ctx.request_repaint();
            }
        } else {
            self.prefs.data.window_state.observe(&viewport);
        }
        self.poll();
        self.style(&ctx);
        if primary_shortcut(&ctx, egui::Key::O) {
            self.pick_workspace(false);
        }
        if primary_shortcut(&ctx, egui::Key::N) {
            self.pick_workspace(true);
        }
        if primary_shortcut(&ctx, egui::Key::Comma) {
            self.open_overlay(Overlay::Settings);
        }
        if (self.overlay.is_some() || self.permission.is_some())
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            if let Some(permission) = self.permission.take() {
                let _ = permission.answer.send(PermissionAnswer::Deny);
            }
            self.overlay = None;
            self.focus_input = true;
        }
        if self.busy
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::C))
            && let Some(client) = &self.client
        {
            client.abort();
        }
        if self.busy && ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::P)) {
            self.pause_after_tool = true;
        }
        if self.workspace.is_none() {
            egui::CentralPanel::default().show(ui, |ui| self.welcome(ui));
        } else {
            self.sidebar(ui);
            self.composer(ui, &ctx);
            self.status(ui);
            self.transcript(ui);
        }
        self.overlays(&ctx);
        if self.busy || self.client.is_some() {
            ctx.request_repaint_after(Duration::from_millis(if self.busy { 16 } else { 100 }));
        }
        #[cfg(feature = "capture")]
        self.capture.update(&ctx);
        if ctx.input(|i| i.viewport().close_requested())
            && let Some(client) = &self.client
        {
            client.abort();
        }
    }
}
fn show_modal<T>(
    ctx: &egui::Context,
    id: egui::Id,
    title: &str,
    contents: impl FnOnce(&mut egui::Ui) -> T,
) -> egui::ModalResponse<T> {
    let response = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).accessible_name(title))
        .show(ctx, contents);
    // Hover-only areas do not publish their final geometry through WidgetInfo.
    // Give native accessibility clients the dialog's measured frame explicitly.
    ctx.accesskit_node_builder(id, |node| {
        let rect = response.response.rect;
        node.set_bounds(egui::accesskit::Rect {
            x0: f64::from(rect.min.x),
            y0: f64::from(rect.min.y),
            x1: f64::from(rect.max.x),
            y1: f64::from(rect.max.y),
        });
        node.set_modal();
    });
    response
}

fn primary_shortcut(ctx: &egui::Context, key: egui::Key) -> bool {
    ctx.input_mut(|input| {
        input.consume_key(egui::Modifiers::COMMAND, key)
            || input.consume_key(egui::Modifiers::CTRL, key)
    })
}
fn summarize(name: &str, input: &serde_json::Map<String, serde_json::Value>) -> String {
    let key = match name {
        "read_file" | "write_file" | "edit_file" => "path",
        "list_dir" => "path",
        "grep" | "glob" => "pattern",
        "run_command" => "command",
        _ => "",
    };
    format!(
        "{name} {}",
        input
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
    )
    .trim()
    .into()
}

#[cfg(test)]
mod accessibility_tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use coded_core::types::{PermissionCategory, PermissionRequest};
    use std::collections::{HashMap, HashSet};

    fn isolated_app() -> (tempfile::TempDir, egui::Context, CodedApp) {
        let dir = tempfile::tempdir().expect("isolated home");
        let mut env = ConfigEnvironment::isolated(dir.path().into(), dir.path().into());
        env.set("CODED_HOME", dir.path().to_string_lossy());
        let prefs = PreferenceStore::load(&env).expect("preferences");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let app = CodedApp::initialize(&ctx, env, prefs, None);
        (dir, ctx, app)
    }

    fn composer_frame(app: &mut CodedApp, ctx: &egui::Context, mut events: Vec<egui::Event>) {
        let modifiers = events
            .iter()
            .find_map(|event| match event {
                egui::Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200.0, 800.0),
                )),
                events,
                ..Default::default()
            },
            |ui| app.composer(ui, ctx),
        );
        output.textures_delta.clear();
    }

    fn composer_at(app: &mut CodedApp, ctx: &egui::Context, text: &str, cursor: usize) {
        app.input = text.into();
        composer_frame(app, ctx, vec![]);
        let id = egui::Id::unique("composer-input");
        let mut state = egui::TextEdit::load_state(ctx, id).expect("composer state");
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(cursor),
            )));
        state.store(ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
        // Let the widget install its navigation filter before the key event.
        composer_frame(app, ctx, vec![]);
    }

    fn key_event(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn composer_submit_does_not_insert_newline_at_caret() {
        let (_dir, ctx, mut app) = isolated_app();
        composer_at(&mut app, &ctx, "abİ😀cd", 3);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(app.history, ["abİ😀cd"]);
        assert!(app.input.is_empty());
    }

    #[test]
    fn composer_shift_enter_inserts_at_caret_without_submission() {
        let (_dir, ctx, mut app) = isolated_app();
        composer_at(&mut app, &ctx, "abİ😀cd", 3);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Enter, egui::Modifiers::SHIFT)],
        );
        assert_eq!(app.input, "abİ\n😀cd");
        assert!(app.history.is_empty());
    }

    #[test]
    fn composer_primary_enter_appends_newline_without_submission() {
        for modifiers in [egui::Modifiers::CTRL, egui::Modifiers::MAC_CMD] {
            let (_dir, ctx, mut app) = isolated_app();
            composer_at(&mut app, &ctx, "abİ😀cd", 3);
            composer_frame(&mut app, &ctx, vec![key_event(egui::Key::Enter, modifiers)]);
            assert_eq!(app.input, "abİ😀cd\n");
            assert!(app.history.is_empty());
        }
    }

    #[test]
    fn composer_enter_matches_executed_original_handler_actions() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/evidence/original-desktop-enter.json"
        ))
        .expect("source fixture");
        for case in fixture["cases"].as_array().expect("cases") {
            let (_dir, ctx, mut app) = isolated_app();
            composer_at(&mut app, &ctx, "abİ😀cd", 3);
            let m = &case["modifiers"];
            let modifiers = egui::Modifiers {
                shift: m["shiftKey"].as_bool().unwrap_or(false),
                ctrl: m["ctrlKey"].as_bool().unwrap_or(false),
                mac_cmd: m["metaKey"].as_bool().unwrap_or(false),
                alt: m["altKey"].as_bool().unwrap_or(false),
                ..Default::default()
            };
            composer_frame(&mut app, &ctx, vec![key_event(egui::Key::Enter, modifiers)]);
            let actions = case["actions"].as_array().expect("actions");
            if let Some(action) = actions.iter().find(|a| a["type"] == "submit") {
                assert_eq!(
                    app.history,
                    [action["value"].as_str().expect("submitted value")]
                );
            } else {
                assert!(app.history.is_empty());
                if let Some(action) = actions.iter().find(|a| a["type"] == "change") {
                    assert_eq!(app.input, action["value"].as_str().expect("changed value"));
                } else {
                    assert_eq!(app.input, "abİ\n😀cd");
                }
            }
        }
    }

    #[test]
    fn composer_enter_and_completion_require_input_focus() {
        for text in ["ordinary input", "/he"] {
            let (_dir, ctx, mut app) = isolated_app();
            composer_at(&mut app, &ctx, text, text.chars().count());
            ctx.memory_mut(|memory| memory.request_focus(egui::Id::unique("other-control")));
            composer_frame(
                &mut app,
                &ctx,
                vec![key_event(egui::Key::Enter, egui::Modifiers::NONE)],
            );
            assert_eq!(app.input, text);
            assert!(app.history.is_empty());
        }
        let (_dir, ctx, mut app) = isolated_app();
        composer_at(&mut app, &ctx, "/he", 3);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(app.input, "/help ");
        assert!(app.history.is_empty());
    }

    #[test]
    fn composer_completion_retains_surrounding_text_and_caret() {
        let (_dir, ctx, mut app) = isolated_app();
        composer_at(&mut app, &ctx, "😀 /mo suffix", 5);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Tab, egui::Modifiers::NONE)],
        );
        assert_eq!(app.input, "😀 /mode  suffix");
        assert!(app.history.is_empty());
        let cursor = egui::TextEdit::load_state(&ctx, egui::Id::unique("composer-input"))
            .expect("state")
            .cursor
            .char_range()
            .expect("cursor")
            .primary
            .index;
        assert_eq!(usize::from(cursor), 8);
    }

    #[test]
    fn composer_escape_dismisses_until_edit_and_all_source_choices_are_reachable() {
        let (_dir, ctx, mut app) = isolated_app();
        composer_at(&mut app, &ctx, "/he", 3);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert_eq!(app.input, "/he");
        assert!(app.completion_dismissed);
        composer_frame(&mut app, &ctx, vec![egui::Event::Text("l".into())]);
        assert_eq!(app.input, "/hel");
        assert!(!app.completion_dismissed);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(app.input, "/help ");
        assert!(app.history.is_empty());

        let (_dir, ctx, mut app) = isolated_app();
        composer_at(&mut app, &ctx, "/", 1);
        for _ in 0..10 {
            composer_frame(
                &mut app,
                &ctx,
                vec![key_event(egui::Key::ArrowDown, egui::Modifiers::NONE)],
            );
        }
        assert_eq!(app.completion, 10);
        composer_frame(
            &mut app,
            &ctx,
            vec![key_event(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(app.input, "/exit ");
        assert!(app.history.is_empty());
    }

    #[test]
    fn native_quit_saves_last_observed_window_without_close_event() {
        let (_dir, _ctx, mut app) = isolated_app();
        app.prefs
            .data
            .other
            .insert("legacySetting".into(), serde_json::json!({"keep": true}));
        app.prefs.data.window_state.observe(&egui::ViewportInfo {
            outer_rect: Some(egui::Rect::from_min_size(
                egui::pos2(82.0, 64.0),
                egui::vec2(980.0, 720.0),
            )),
            maximized: Some(false),
            ..Default::default()
        });
        assert!(!app.prefs.path.exists());
        eframe::App::on_exit(&mut app, None);
        let loaded = PreferenceStore::load(&app.env).expect("shutdown preferences");
        assert_eq!(
            (
                loaded.data.window_state.width,
                loaded.data.window_state.height
            ),
            (980.0, 720.0)
        );
        assert_eq!(
            (loaded.data.window_state.x, loaded.data.window_state.y),
            (Some(82.0), Some(64.0))
        );
        assert_eq!(
            loaded.data.other["legacySetting"],
            serde_json::json!({"keep": true})
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&loaded.path)
                    .expect("saved file")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
    }

    fn dialog_labels(
        app: &mut CodedApp,
        ctx: &egui::Context,
        title: &str,
        open: impl Fn(&mut CodedApp),
    ) -> Vec<String> {
        let mut final_names = Vec::new();
        for frame in 0..8 {
            if frame == 2 {
                open(app);
            }
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1200.0, 800.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    app.style(ctx);
                    egui::CentralPanel::default().show(ui, |ui| app.welcome(ui));
                    app.overlays(ctx);
                },
            );
            // Inspect real widget semantics without requiring a GPU renderer.
            output.textures_delta.clear();
            let update = output
                .platform_output
                .accesskit_update
                .expect("tree update");
            let nodes: HashMap<_, _> = update.nodes.iter().map(|(id, node)| (*id, node)).collect();
            let mut pending = vec![(update.tree.expect("root").root, false)];
            let mut visited = HashSet::new();
            let mut names = Vec::new();
            while let Some((id, in_dialog)) = pending.pop() {
                assert!(
                    visited.insert(id),
                    "semantic tree must not contain cycles or repeated children"
                );
                let node = nodes.get(&id).expect("all child references resolve");
                let in_dialog = in_dialog || node.role() == egui::accesskit::Role::Dialog;
                pending.extend(node.children().iter().map(|id| (*id, in_dialog)));
                if node.role() == egui::accesskit::Role::Dialog {
                    assert_eq!(node.label(), Some(title));
                    assert!(node.is_modal());
                    let bounds = node.bounds().expect("native clients need a dialog frame");
                    assert!(bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0);
                }
                if in_dialog {
                    if let Some(label) = node.label() {
                        names.push(label.to_owned());
                    }
                    if let Some(value) = node.value() {
                        names.push(value.to_owned());
                    }
                }
            }
            final_names = names;
        }
        final_names
    }

    #[test]
    fn first_settings_dialog_exposes_provider_controls_without_pointer_input() {
        let (_dir, ctx, mut app) = isolated_app();
        let names = dialog_labels(&mut app, &ctx, "Ayarlar", |app| {
            app.open_overlay(Overlay::Settings)
        });
        for label in [
            "Ayarlar",
            "Sağlayıcılar",
            "Görünüm",
            "Anthropic",
            "API Anahtarı",
        ] {
            assert!(
                names.iter().any(|name| name == label),
                "missing {label}: {names:?}"
            );
        }
    }

    #[test]
    fn shell_permission_dialog_only_offers_one_shot_approval() {
        let (_dir, ctx, mut app) = isolated_app();
        let names = dialog_labels(&mut app, &ctx, "Permission Required", |app| {
            let (answer, _receiver) = tokio::sync::oneshot::channel();
            app.permission = Some(PendingPermission {
                request: PermissionRequest {
                    tool: "run_command".into(),
                    category: PermissionCategory::Shell,
                    input: Default::default(),
                    summary: "Run an isolated test command".into(),
                    diff: None,
                    reason: Some("Ask policy".into()),
                    warning: None,
                },
                answer,
            });
        });
        for label in ["Permission Required", "run_command", "Deny", "Allow Once"] {
            assert!(
                names.iter().any(|name| name == label),
                "missing {label}: {names:?}"
            );
        }
        assert!(!names.iter().any(|name| name == "Always Allow"));
    }
}
