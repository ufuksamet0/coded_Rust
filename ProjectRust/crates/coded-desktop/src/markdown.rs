use eframe::egui::{self, Color32, FontId, TextFormat, text::LayoutJob};

/// The desktop's original subset: fenced code, inline code, bold and italic.
/// A single selectable galley preserves copying through mixed-format content.
pub fn show(ui: &mut egui::Ui, text: &str, color: Color32, accent: Color32, code_bg: Color32) {
    let mut job = LayoutJob::default();
    let mut rest = text;
    while !rest.is_empty() {
        let mut matched = false;
        for (delimiter, bold, italic, code) in [
            ("```", false, false, true),
            ("`", false, false, true),
            ("**", true, false, false),
            ("*", false, true, false),
        ] {
            if let Some(tail) = rest.strip_prefix(delimiter) {
                if delimiter == "```" {
                    if let Some(newline) = tail.find('\n')
                        && let Some(end) = tail[newline + 1..].find("\n```")
                    {
                        let content = &tail[newline + 1..newline + 1 + end];
                        append(
                            &mut job,
                            &format!("\n{content}\n"),
                            color,
                            false,
                            false,
                            true,
                            accent,
                            code_bg,
                        );
                        rest = &tail[newline + 1 + end + 4..];
                        matched = true;
                        break;
                    }
                } else if let Some(end) = tail.find(delimiter)
                    && end > 0
                {
                    let content = &tail[..end];
                    if !content.contains(if delimiter == "`" { '`' } else { '*' }) {
                        append(
                            &mut job, content, color, bold, italic, code, accent, code_bg,
                        );
                        rest = &tail[end + delimiter.len()..];
                        matched = true;
                        break;
                    }
                }
            }
        }
        if !matched {
            let end = rest
                .char_indices()
                .skip(1)
                .find(|(_, c)| *c == '`' || *c == '*')
                .map(|(i, _)| i)
                .unwrap_or(rest.len());
            append(
                &mut job,
                &rest[..end],
                color,
                false,
                false,
                false,
                accent,
                code_bg,
            );
            rest = &rest[end..];
        }
    }
    ui.add(egui::Label::new(job).selectable(true).wrap());
}

#[allow(clippy::too_many_arguments)]
fn append(
    job: &mut LayoutJob,
    text: &str,
    color: Color32,
    bold: bool,
    italic: bool,
    code: bool,
    accent: Color32,
    code_bg: Color32,
) {
    let format = TextFormat {
        font_id: if code {
            FontId::monospace(12.0)
        } else {
            FontId::proportional(14.0)
        },
        color: if code { accent } else { color },
        italics: italic,
        background: if code { code_bg } else { Color32::TRANSPARENT },
        ..Default::default()
    };
    // egui font families, rather than artificially increasing size, will carry
    // native weight selection once the exact platform font gate is exercised.
    let mut format = format;
    if bold {
        format.font_id = FontId::new(14.0, egui::FontFamily::Name("coded-bold".into()));
    }
    job.append(text, 0.0, format);
}
