use super::{Overlay, State, commands::COMMANDS};
use coded_core::config::Theme;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Wrap},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub struct Monitor {
    pub name: String,
    pub version: String,
    pub branch: String,
    pub technologies: Vec<String>,
    pub cores: usize,
    pub load: Option<f64>,
    pub used: u64,
    pub total: u64,
    pub rss: u64,
    system: Option<sysinfo::System>,
    refreshed: Instant,
}
impl Monitor {
    pub fn new(workspace: &Path) -> Self {
        let package = std::fs::read(workspace.join("package.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .unwrap_or_default();
        let name = package["name"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| {
                workspace
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| workspace.display().to_string())
            });
        let mut deps = std::collections::BTreeMap::new();
        for key in ["dependencies", "devDependencies"] {
            if let Some(map) = package[key].as_object() {
                for (name, version) in map {
                    deps.insert(name.clone(), version.as_str().unwrap_or("—").to_owned());
                }
            }
        }
        let technologies = deps
            .into_iter()
            .map(|(name, version)| format!("{name} {}", version.trim_start_matches(['~', '^'])))
            .take(6)
            .collect();
        let branch = std::process::Command::new("git")
            .args(["branch", "--show-current"])
            .current_dir(workspace)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().into())
            .unwrap_or_default();
        let mut monitor = Self {
            name,
            version: package["version"].as_str().unwrap_or("").into(),
            branch,
            technologies,
            cores: std::thread::available_parallelism()
                .map(usize::from)
                .unwrap_or(1),
            load: None,
            used: 0,
            total: 0,
            rss: 0,
            system: sysinfo::System::new().ok(),
            refreshed: Instant::now() - Duration::from_secs(3),
        };
        monitor.refresh();
        monitor
    }
    pub fn refresh(&mut self) {
        if self.refreshed.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.refreshed = Instant::now();
        let Some(system) = self.system.as_mut() else {
            return;
        };
        system.refresh_memory();
        self.total = system.total_memory();
        self.used = self.total.saturating_sub(system.free_memory());
        self.load = sysinfo::System::load_average()
            .ok()
            .map(|load| (load.one / self.cores as f64).clamp(0.0, 1.0));
        if let Ok(pid) = sysinfo::get_current_pid() {
            system.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
            self.rss = system.process(pid).map(|p| p.memory()).unwrap_or(0);
        }
    }
}
struct Palette {
    accent: Color,
    text: Color,
    muted: Color,
    faint: Color,
    border: Color,
    panel: Color,
    success: Color,
    error: Color,
    warning: Color,
}
impl Palette {
    fn new(theme: &Theme) -> Self {
        let rgb = |h: u32| Color::Rgb((h >> 16) as u8, (h >> 8) as u8, h as u8);
        if *theme == Theme::Light {
            Self {
                accent: rgb(0x7c3aed),
                text: rgb(0x1e1b2e),
                muted: rgb(0x5b5470),
                faint: rgb(0x8b849e),
                border: rgb(0xddd6fe),
                panel: rgb(0xf7f5ff),
                success: rgb(0x059669),
                error: rgb(0xe11d48),
                warning: rgb(0xb45309),
            }
        } else {
            Self {
                accent: rgb(0xa78bfa),
                text: rgb(0xece9f7),
                muted: rgb(0xa79fc4),
                faint: rgb(0x6f6788),
                border: rgb(0x3a2f63),
                panel: rgb(0x12111f),
                success: rgb(0x34d399),
                error: rgb(0xfb7185),
                warning: rgb(0xfbbf24),
            }
        }
    }
}
fn block<'a>(title: impl Into<Line<'a>>, p: &Palette) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(p.border))
        .title(title)
        .style(Style::default().fg(p.text).bg(p.panel))
}
fn safe(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}
fn lines(text: &str, color: Color, width: u16) -> Vec<Line<'static>> {
    let width = usize::from(width.max(1));
    let mut out = vec![];
    for source in safe(text).split('\n') {
        let mut line = String::new();
        let mut count = 0;
        for cluster in source.graphemes(true) {
            let cluster = if cluster == "\t" { "    " } else { cluster };
            let size = cluster.width();
            if count + size > width && !line.is_empty() {
                out.push(Line::styled(
                    std::mem::take(&mut line),
                    Style::default().fg(color),
                ));
                count = 0;
            }
            line.push_str(cluster);
            count += size;
        }
        out.push(Line::styled(line, Style::default().fg(color)));
    }
    out
}
fn center(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width.saturating_sub(2));
    let height = height.min(area.height.saturating_sub(2));
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}
pub fn draw(frame: &mut Frame, state: &State) {
    let p = Palette::new(&state.config.ui.theme);
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().fg(p.text).bg(p.panel)),
        area,
    );
    let geometry = super::geometry::Geometry::new(
        usize::from(area.width),
        usize::from(area.height),
        &state.input.text,
        state.permission.is_some() || state.overlay.is_some(),
    );
    let areas = geometry.fit(area);
    let layout = [areas.header, areas.body, areas.input, areas.status];
    let active = "●";
    let header = Line::from(vec![
        Span::styled(
            " ◈ Coded ",
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("v{}  ", crate::commands::VERSION),
            Style::default().fg(p.faint),
        ),
        Span::styled(
            if area.width >= 100 {
                " Sohbet  Modeller  Oturumlar  Yardım    "
            } else {
                ""
            },
            Style::default().fg(p.muted),
        ),
        Span::styled(
            format!("{active} {} · {}", state.model, state.mode),
            Style::default().fg(if state.busy { p.accent } else { p.success }),
        ),
    ]);
    frame.render_widget(Paragraph::new(header).block(block("", &p)), layout[0]);
    if let Some(rail_area) = areas.rail {
        rail(frame, state, rail_area, &p);
    }
    let body = areas.chat;
    let width = body.width.saturating_sub(2);
    let window = super::window::items(
        &state.timeline.items,
        usize::from(body.width.saturating_sub(2).max(24)),
        usize::from(body.height.saturating_sub(1).max(4)),
        state.scroll,
    );
    let mut transcript = vec![];
    if window.start == 0 && window.end > 0 {
        transcript.extend(lines(
            &format!(
                "◈ Coded · {}\n{}\n",
                state.monitor.name,
                state.workspace.display()
            ),
            p.accent,
            width,
        ));
    }
    for index in window.start.max(1)..window.end {
        let item = &state.timeline.items[index - 1];
        transcript.extend(super::transcript::render_item(
            item,
            width,
            [
                p.accent, p.text, p.muted, p.faint, p.border, p.success, p.error,
            ],
            &state.config.ui.theme,
            state.env.get("NO_COLOR").is_some(),
            state.verbose,
            &mut state.markdown.borrow_mut(),
        ));
    }
    if let Some(text) = &state.streaming
        && !text.is_empty()
    {
        transcript.push(Line::default());
        transcript.push(Line::styled(
            format!(
                "◈ Coded {}",
                super::transcript::spinner(super::transcript::now().max(0) as u64)
            ),
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
        ));
        transcript.extend(state.markdown.borrow_mut().render(
            &format!("{text}▍"),
            width,
            &state.config.ui.theme,
            state.env.get("NO_COLOR").is_some(),
        ));
    }
    if let Some(tool) = &state.tool {
        transcript.extend(super::transcript::render_running(
            &tool.summary,
            tool.started.elapsed().as_millis() as f64,
            super::transcript::now().max(0) as u64,
            width,
            [p.accent, p.text, p.faint, p.border],
        ));
    }
    let visible = usize::from(body.height.saturating_sub(2));
    let hints = usize::from(window.hidden_above > 0) + usize::from(window.scrolled);
    let start = transcript
        .len()
        .saturating_sub(visible.saturating_sub(hints));
    let mut selected = Vec::new();
    if window.hidden_above > 0 {
        selected.push(Line::styled(
            format!("↑ {} önceki mesaj · PgUp", window.hidden_above),
            Style::default().fg(p.faint),
        ));
    }
    selected.extend_from_slice(&transcript[start..]);
    if window.scrolled {
        selected.push(Line::styled("PgDn en sona ↓", Style::default().fg(p.faint)));
    }
    frame.render_widget(
        Paragraph::new(selected).block(block(
            if state.scroll > 0 {
                " Sohbet · ↑ geçmiş "
            } else {
                " Sohbet "
            },
            &p,
        )),
        body,
    );
    let input = if state.busy {
        if state.permission.is_some() {
            "Onay bekliyor..."
        } else {
            "Çalışıyor · Ctrl+C durdur"
        }
    } else {
        &state.input.text
    };
    let input_width = layout[2].width.saturating_sub(2);
    let input_rows = layout[2].height.saturating_sub(3);
    let cursor_row = state.input.row_col(usize::from(input_width.max(1))).0;
    let input_scroll = cursor_row.saturating_sub(usize::from(input_rows.saturating_sub(1)));
    frame.render_widget(block(" › Mesaj ", &p), layout[2]);
    let input_area = Rect::new(
        layout[2].x + u16::from(layout[2].width > 0),
        layout[2].y + u16::from(layout[2].height > 0),
        input_width,
        input_rows,
    );
    frame.render_widget(
        Paragraph::new(safe(input))
            .wrap(Wrap { trim: false })
            .scroll((input_scroll.min(usize::from(u16::MAX)) as u16, 0)),
        input_area,
    );
    if layout[2].height >= 3 {
        frame.render_widget(
            Paragraph::new(super::palette::clipped(
                "/ komutlar · @ dosya · ctrl+j satır",
                input_width,
            ))
            .style(Style::default().fg(p.faint)),
            Rect::new(input_area.x, layout[2].bottom() - 2, input_width, 1),
        );
    }
    let total = super::usage::total(state.usage);
    let budget = state.config.limits.context_tokens;
    let status = if state.busy {
        let elapsed = state.started.elapsed().as_secs_f64();
        format!(
            "⠋ {} · {:.1}s{}{} · Ctrl+C durdur · Ctrl+P duraklat",
            if state.permission.is_some() {
                "Onay bekliyor"
            } else if state.tool.is_some() {
                "Araç"
            } else if state.streaming.is_some() {
                "Yazıyor"
            } else {
                "Düşünüyor"
            },
            elapsed,
            if state.usage_tracker.rate() > 0 {
                format!(" · {} tok/s", state.usage_tracker.rate())
            } else {
                String::new()
            },
            if total > 0 {
                format!(" · {} token", super::usage::format_tokens(total))
            } else {
                String::new()
            }
        )
    } else if area.width < 80 {
        format!(
            " Hazır {}{}   /help",
            state.mode,
            if total > 0 {
                format!(" · {}", super::usage::format_tokens(total))
            } else {
                String::new()
            }
        )
    } else {
        format!(
            "● Hazır │ {} │ {}{} │ {}",
            state.monitor.name,
            state.mode,
            if budget > 0 {
                format!(
                    " │ ctx {}/{} {}",
                    super::usage::format_tokens(total),
                    super::usage::format_tokens(budget),
                    super::usage::context_bar(total, budget, 6)
                )
            } else {
                String::new()
            },
            if area.width >= 104 {
                "/ komutlar · @ dosya · Shift+Tab mod"
            } else {
                "/help"
            }
        )
    };
    frame.render_widget(
        Paragraph::new(status).style(Style::default().fg(p.muted)),
        layout[3],
    );
    if state.overlay.is_none() && state.permission.is_none() && !state.busy {
        let (row, col) = state
            .input
            .row_col(usize::from(layout[2].width.saturating_sub(2)));
        frame.set_cursor_position((
            layout[2].x + 1 + col as u16,
            layout[2].y
                + 1
                + (row.saturating_sub(input_scroll) as u16).min(input_rows.saturating_sub(1)),
        ));
        let completions = state.completions();
        if let Some(query) = super::commands::slash_query(&state.input.text) {
            let matches = state.command_search.filter(query);
            let palette_layout = super::palette::PaletteLayout::new(
                area.width,
                area.height,
                matches.len(),
                state.completion,
            );
            let available = layout[2].y.saturating_sub(area.y + 4);
            let height = palette_layout.height(matches.len()).min(available);
            if height > 2 {
                let rect = Rect::new(
                    layout[2].x,
                    layout[2].y - height - 1,
                    layout[2].width,
                    height,
                );
                frame.render_widget(Clear, Rect::new(rect.x, rect.y, rect.width, height + 1));
                frame.render_widget(
                    Block::default().style(Style::default().bg(p.panel)),
                    Rect::new(rect.x, rect.y, rect.width, height + 1),
                );
                frame.render_widget(
                    super::palette::CommandPalette {
                        commands: &matches,
                        query,
                        layout: palette_layout,
                        theme: &state.config.ui.theme,
                    },
                    rect,
                );
            }
        } else if !completions.is_empty() {
            let height = completions.len().min(6) as u16;
            let selected = state.completion.min(completions.len() - 1);
            let first_visible = selected
                .saturating_sub(5)
                .min(completions.len().saturating_sub(6));
            let rect = Rect::new(
                layout[2].x,
                layout[2].y.saturating_sub(height + 1),
                layout[2].width,
                height,
            );
            let cleared = Rect::new(rect.x, rect.y, rect.width, height + 1);
            frame.render_widget(Clear, cleared);
            frame.render_widget(
                Block::default().style(Style::default().bg(p.panel)),
                cleared,
            );
            frame.render_widget(
                Paragraph::new(
                    completions
                        .into_iter()
                        .enumerate()
                        .skip(first_visible)
                        .take(6)
                        .map(|(i, c)| {
                            Line::styled(
                                super::palette::clipped(
                                    &format!("{} {c}", if i == selected { "❯" } else { " " }),
                                    rect.width,
                                ),
                                Style::default().fg(if i == selected { p.accent } else { p.muted }),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
                .style(Style::default().bg(p.panel)),
                rect,
            );
            if let Some(preview) = state.file_preview.value() {
                let available = rect.y.saturating_sub(area.y + 4);
                let preview_height =
                    (preview.lines.len() as u16 + 3 + u16::from(preview.truncated)).min(available);
                if preview_height >= 3 {
                    let preview_rect = Rect::new(
                        rect.x,
                        rect.y - preview_height - 1,
                        rect.width,
                        preview_height,
                    );
                    let width = preview_rect.width.saturating_sub(4);
                    let mut content = vec![Line::styled(
                        super::palette::clipped(&format!("@{}", preview.file), width),
                        Style::default().fg(p.faint),
                    )];
                    content.extend(preview.lines.iter().map(|line| {
                        Line::styled(
                            super::palette::clipped(line, width),
                            Style::default().fg(p.muted),
                        )
                    }));
                    if preview.truncated {
                        content.push(Line::styled("…", Style::default().fg(p.faint)));
                    }
                    let cleared = Rect::new(
                        preview_rect.x,
                        preview_rect.y,
                        preview_rect.width,
                        preview_height + 1,
                    );
                    frame.render_widget(Clear, cleared);
                    frame.render_widget(
                        Block::default().style(Style::default().bg(p.panel)),
                        cleared,
                    );
                    frame.render_widget(
                        Paragraph::new(content)
                            .block(block("", &p).padding(Padding::horizontal(1))),
                        preview_rect,
                    );
                }
            }
        }
    }
    if let Some(pending) = &state.permission {
        let request = &pending.request;
        let dangerous = super::permission::dangerous(request);
        let rect = center(area, 90, area.height.saturating_sub(2));
        frame.render_widget(Clear, rect);
        let width = rect.width.saturating_sub(4);
        let mut header = lines(
            &super::permission::localize_summary(&request.summary),
            p.text,
            width,
        );
        if let Some(path) = request
            .input
            .get("path")
            .and_then(serde_json::Value::as_str)
        {
            header.extend(lines(path, p.muted, width));
        }
        if let Some(reason) = &request.reason {
            header.extend(lines(
                &super::permission::localize_reason(reason),
                p.muted,
                width,
            ));
        }
        if let Some(warning) = &request.warning {
            header.extend(lines(
                &super::permission::localize_warning(warning),
                p.error,
                width,
            ));
        }
        let mut footer = lines(
            if dangerous {
                "İzin vermek için evet yaz + Enter · n veya Esc reddet"
            } else {
                "y / Enter izin ver · a oturum boyunca · n reddet"
            },
            p.warning,
            width,
        );
        footer.extend(lines(
            if dangerous {
                "Ctrl+E editörde incele · d diff"
            } else {
                "d diff · ↑↓ kaydır · e / Ctrl+E editörde incele"
            },
            p.faint,
            width,
        ));
        if dangerous {
            footer.extend(lines(
                &format!("❯ {}", state.permission_ui.typed),
                p.text,
                width,
            ));
        }
        let available = usize::from(rect.height.saturating_sub(2));
        // Reserve approval controls before allocating diff rows on short screens.
        header.truncate(available.saturating_sub(footer.len() + 1));
        let mut content = header;
        let diff_space = available.saturating_sub(content.len() + footer.len() + 1);
        if request.diff.is_some() {
            let offset = if state.permission_ui.expanded {
                0
            } else {
                state.permission_ui.offset
            };
            let wanted = if state.permission_ui.expanded {
                200
            } else {
                super::permission::WINDOW
            };
            let limit = wanted.min(diff_space.saturating_sub(2));
            if limit > 0 {
                let mut rendered = state.permission_ui.diff.render(
                    offset,
                    limit,
                    [p.faint, p.success, p.error, p.muted],
                );
                rendered.truncate(diff_space);
                content.extend(rendered);
            }
        }
        content.push(Line::default());
        content.extend(footer);
        frame.render_widget(
            Paragraph::new(content).block(block(
                format!(
                    " {} · {} ",
                    if dangerous {
                        "Tehlikeli işlem"
                    } else {
                        "Onay gerekli"
                    },
                    request.tool
                ),
                &p,
            )),
            rect,
        );
        return;
    }
    if let Some(overlay) = &state.overlay {
        let rect = center(area, 90, 24);
        frame.render_widget(Clear, rect);
        let title = match overlay {
            Overlay::Help => "Yardım",
            Overlay::Models => "Modeller",
            Overlay::Modes => "Ajan modu",
            Overlay::Sessions => "Oturumlar",
            Overlay::Providers => "Sağlayıcılar",
            Overlay::Provider { .. } => "Sağlayıcı kurulumu",
        };
        let mut content = vec![];
        match overlay {
            Overlay::Help => {
                for command in COMMANDS {
                    content.extend(lines(
                        &format!("/{:<10} {}", command.name, command.description),
                        p.text,
                        rect.width.saturating_sub(4),
                    ));
                }
                content.extend(lines("Enter gönder · Ctrl+J satır · Ctrl+C durdur/temizle/çık\nCtrl+W kelime sil · Ctrl+U/K satır sil · Alt+D ayrıntı\nAlt+2/3/4 modeller/oturumlar/yardım · Shift+Tab mod",p.muted,rect.width.saturating_sub(4)));
            }
            Overlay::Provider {
                id,
                key,
                url,
                field,
            } => {
                content.extend(lines(&format!("{id}\n\nAPI anahtarı: {}{}\n\nBase URL: {}{}\n\nTab alan değiştir · Enter bağla · Esc geri",if *field==0{"› "}else{""},"•".repeat(key.text.chars().count()),if *field==1{"› "}else{""},url.text),p.text,rect.width.saturating_sub(4)));
            }
            _ => {
                content.push(Line::styled(
                    format!("Ara: {}", state.query.text),
                    Style::default().fg(p.accent),
                ));
                let items = state.overlay_items();
                let visible = rect.height.saturating_sub(5) as usize;
                let start = state.selection.saturating_sub(visible.saturating_sub(1));
                for (i, (_, label)) in items.iter().enumerate().skip(start).take(visible) {
                    content.push(Line::styled(
                        format!(
                            "{} {}",
                            if i == state.selection { "›" } else { " " },
                            safe(label)
                        ),
                        Style::default().fg(if i == state.selection {
                            p.accent
                        } else {
                            p.text
                        }),
                    ));
                }
                if items.is_empty() {
                    content.push(Line::styled(
                        "Sonuç yok. Sağlayıcı bağlamak için /providers.",
                        Style::default().fg(p.muted),
                    ));
                }
            }
        }
        frame.render_widget(
            Paragraph::new(content).block(block(format!(" {title} · Esc kapat "), &p)),
            rect,
        );
    }
}
fn rail(frame: &mut Frame, state: &State, area: Rect, p: &Palette) {
    let mut text = vec![Line::styled("ARAÇLAR", Style::default().fg(p.accent))];
    let mode = coded_core::modes::get_mode(&state.config, &state.mode).ok();
    for tool in [
        "read_file",
        "write_file",
        "edit_file",
        "list_dir",
        "glob",
        "grep",
        "run_command",
    ] {
        text.push(Line::styled(
            format!(
                "{} {tool}",
                if mode.as_ref().is_some_and(|m| m.tools.contains(tool)) {
                    "●"
                } else {
                    "○"
                }
            ),
            Style::default().fg(p.muted),
        ));
    }
    text.push(Line::default());
    text.push(Line::styled("PROJE", Style::default().fg(p.accent)));
    text.extend(lines(
        &format!(
            "{} {}\n{}",
            state.monitor.name, state.monitor.version, state.monitor.branch
        ),
        p.text,
        area.width.saturating_sub(4),
    ));
    text.push(Line::default());
    text.push(Line::styled("KAYNAKLAR", Style::default().fg(p.accent)));
    text.extend(lines(
        &format!(
            "CPU {} · {} çekirdek\nRAM {:.1}/{:.1} GiB\nRSS {:.0} MiB",
            state
                .monitor
                .load
                .map(|load| format!("{:.0}%", load * 100.0))
                .unwrap_or_else(|| "—".into()),
            state.monitor.cores,
            state.monitor.used as f64 / 1073741824.0,
            state.monitor.total as f64 / 1073741824.0,
            state.monitor.rss as f64 / 1048576.0
        ),
        p.muted,
        area.width.saturating_sub(4),
    ));
    if area.height >= 27 {
        let total = super::usage::total(state.usage);
        let budget = state.config.limits.context_tokens;
        text.push(Line::default());
        text.push(Line::styled(
            format!("BAĞLAM {}%", super::usage::percentage(total, budget)),
            Style::default().fg(p.accent),
        ));
        text.push(Line::styled(
            super::usage::context_bar(total, budget, 12),
            Style::default().fg(p.accent),
        ));
        text.push(Line::styled(
            format!(
                "{} / {}",
                super::usage::format_tokens(total),
                super::usage::format_tokens(budget)
            ),
            Style::default().fg(p.faint),
        ));
    }
    if area.height >= 35 {
        text.push(Line::default());
        text.push(Line::styled("TEKNOLOJİ", Style::default().fg(p.accent)));
        for tech in &state.monitor.technologies {
            text.extend(lines(tech, p.muted, area.width.saturating_sub(4)));
        }
    }
    frame.render_widget(
        Paragraph::new(text)
            .block(block(" Dashboard ", p))
            .alignment(Alignment::Left),
        area,
    );
}
