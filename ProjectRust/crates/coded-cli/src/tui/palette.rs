//! Adaptive command palette using the original terminal layout contract.
use super::commands::SlashCommand;
use coded_core::config::Theme;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Widget},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Debug)]
pub struct PaletteLayout {
    pub max_visible: usize,
    pub first: usize,
    pub active: usize,
    pub show_args: bool,
    pub show_category: bool,
    pub compact_hint: bool,
}
impl PaletteLayout {
    pub fn new(columns: u16, rows: u16, total: usize, selected: usize) -> Self {
        let max_visible = usize::from(rows.saturating_sub(26)).clamp(4, 10);
        Self {
            max_visible,
            first: selected
                .saturating_sub(max_visible / 2)
                .min(total.saturating_sub(max_visible)),
            active: selected.min(total.saturating_sub(1)),
            show_args: columns >= 74,
            show_category: columns >= 104,
            compact_hint: columns < 86,
        }
    }
    pub fn height(&self, total: usize) -> u16 {
        if total == 0 {
            8
        } else {
            total.min(self.max_visible) as u16 + 6
        }
    }
}

pub struct CommandPalette<'a> {
    pub commands: &'a [&'static SlashCommand],
    pub query: &'a str,
    pub layout: PaletteLayout,
    pub theme: &'a Theme,
}

fn rgb(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub(crate) fn clipped(text: &str, width: u16) -> String {
    let mut clean = String::new();
    for character in text.chars() {
        if character == '\t' {
            clean.push_str("    ");
        } else if !character.is_control() {
            clean.push(character);
        }
    }
    let text = clean.as_str();
    if text.width() <= usize::from(width) {
        return text.into();
    }
    if width == 0 {
        return String::new();
    }
    let mut result = String::new();
    let mut used = 0;
    for cluster in text.graphemes(true) {
        if used + cluster.width() >= usize::from(width) {
            break;
        }
        result.push_str(cluster);
        used += cluster.width();
    }
    result.push('…');
    result
}
fn column(buffer: &mut Buffer, x: u16, y: u16, text: &str, width: u16, style: Style) {
    buffer.set_line(x, y, &Line::styled(clipped(text, width), style), width);
}
fn split_line(buffer: &mut Buffer, x: u16, y: u16, width: u16, left: Line<'_>, right: Line<'_>) {
    let right_width = right.width().min(usize::from(width)) as u16;
    buffer.set_line(
        x,
        y,
        &left,
        width.saturating_sub(right_width.saturating_add(1)),
    );
    buffer.set_line(x + width - right_width, y, &right, right_width);
}

impl Widget for CommandPalette<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let light = *self.theme == Theme::Light;
        let (accent, accent_soft, text, muted, faint, panel, border, yellow) = if light {
            (
                0x7c3aed, 0x6d28d9, 0x1e1b2e, 0x5b5470, 0x8b849e, 0xf7f5ff, 0xede9fe, 0xa16207,
            )
        } else {
            (
                0xa78bfa, 0xc4b5fd, 0xece9f7, 0xa79fc4, 0x6f6788, 0x12111f, 0x2b2150, 0xfcd34d,
            )
        };
        let style = |color| Style::default().fg(rgb(color));
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(style(border))
            .style(style(text).bg(rgb(panel)))
            .render(area, buffer);
        if area.width < 5 || area.height < 3 {
            return;
        }
        let x = area.x + 2;
        let width = area.width - 4;
        let bottom = area.bottom() - 1;
        let mut y = area.y + 1;
        let total = self.commands.len();
        split_line(
            buffer,
            x,
            y,
            width,
            Line::from(vec![
                Span::styled("◈ Komutlar", style(accent).add_modifier(Modifier::BOLD)),
                Span::styled(
                    if total == 0 {
                        " sonuç yok".into()
                    } else {
                        format!(" {total} sonuç")
                    },
                    style(faint),
                ),
            ]),
            Line::styled(
                clipped(
                    &if self.query.is_empty() {
                        "tümü".into()
                    } else {
                        format!("/{}", self.query)
                    },
                    width,
                ),
                style(if self.query.is_empty() {
                    faint
                } else {
                    accent_soft
                }),
            ),
        );
        y += 2;
        if total == 0 {
            if y < bottom {
                column(buffer, x, y, "Eşleşen komut yok.", width, style(yellow));
            }
            y += 1;
            if y < bottom {
                column(
                    buffer,
                    x,
                    y,
                    &if self.layout.compact_hint {
                        "esc ile vazgeç".into()
                    } else {
                        format!("\"{}\" için sonuç bulunamadı · esc ile vazgeç", self.query)
                    },
                    width,
                    style(faint),
                );
            }
            y += 1;
        } else {
            for (position, command) in self
                .commands
                .iter()
                .enumerate()
                .skip(self.layout.first)
                .take(self.layout.max_visible)
            {
                if y >= bottom {
                    break;
                }
                let active = position == self.layout.active;
                column(
                    buffer,
                    x,
                    y,
                    if active { "❯ " } else { "  " },
                    2.min(width),
                    style(if active { accent } else { faint }),
                );
                let mut offset = 2;
                let name_width = 11.min(width.saturating_sub(offset));
                column(
                    buffer,
                    x + offset,
                    y,
                    &format!("/{}", command.name),
                    name_width,
                    if active {
                        style(accent_soft).add_modifier(Modifier::BOLD)
                    } else {
                        style(text)
                    },
                );
                offset += name_width;
                if self.layout.show_args {
                    let args_width = 18.min(width.saturating_sub(offset));
                    column(
                        buffer,
                        x + offset,
                        y,
                        command.args,
                        args_width,
                        style(faint),
                    );
                    offset += args_width;
                }
                let category_width = if self.layout.show_category {
                    (command.category.width() as u16 + 2).min(width.saturating_sub(offset))
                } else {
                    0
                };
                column(
                    buffer,
                    x + offset,
                    y,
                    command.description,
                    width.saturating_sub(offset + category_width),
                    style(if active { text } else { muted }),
                );
                if self.layout.show_category {
                    let color = if !active {
                        faint
                    } else {
                        match command.category {
                            "Model" => {
                                if light {
                                    0x1d4ed8
                                } else {
                                    0x8ab4ff
                                }
                            }
                            "Ajan" => {
                                if light {
                                    0x7c3aed
                                } else {
                                    0xd8b4fe
                                }
                            }
                            "Sohbet" => {
                                if light {
                                    0x047857
                                } else {
                                    0x6ee7b7
                                }
                            }
                            "Oturum" => {
                                if light {
                                    0x0e7490
                                } else {
                                    0x67e8f9
                                }
                            }
                            "Proje" => {
                                if light {
                                    0xa16207
                                } else {
                                    0xfcd34d
                                }
                            }
                            "Sistem" => {
                                if light {
                                    0xbe123c
                                } else {
                                    0xfda4af
                                }
                            }
                            _ => muted,
                        }
                    };
                    column(
                        buffer,
                        x + width - category_width,
                        y,
                        &format!("  {}", command.category),
                        category_width,
                        style(color),
                    );
                }
                y += 1;
            }
        }
        y += 1;
        if y < bottom {
            let hint = if total == 0 {
                "↑↓ gez · esc vazgeç"
            } else if self.layout.compact_hint {
                "↑↓ gez · ⇥ tamamla · ⏎ çalıştır"
            } else {
                "↑↓ gez · ⇥ argüman · ⏎ çalıştır · esc vazgeç"
            };
            let count = if total == 0 {
                String::new()
            } else {
                format!(
                    "{}/{}{}",
                    self.layout.active + 1,
                    total,
                    if total > self.layout.max_visible {
                        " · ↑↓"
                    } else {
                        ""
                    }
                )
            };
            split_line(
                buffer,
                x,
                y,
                width,
                Line::styled(hint, style(faint)),
                Line::styled(count, style(faint)),
            );
        }
    }
}
