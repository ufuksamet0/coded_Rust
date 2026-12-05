#![allow(clippy::expect_used)]
use coded_cli::tui::{
    commands::{CommandSearch, should_run_completion, slash_query},
    palette::{CommandPalette, PaletteLayout},
};
use coded_core::config::Theme;
use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};
use serde_json::{Value, json};

#[test]
fn palette_layout_and_completion_routing_match_executed_source_formulas() {
    let fixture: Value =
        serde_json::from_str(include_str!("command-fixtures.json")).expect("oracle");
    for case in fixture["layouts"].as_array().expect("layouts") {
        let get = |name: &str| case[name].as_u64().expect("number") as usize;
        let layout = PaletteLayout::new(
            get("columns") as u16,
            get("rows") as u16,
            get("total"),
            get("selected"),
        );
        assert_eq!(
            json!({"maxVisible":layout.max_visible,"windowStart":layout.first,"active":layout.active,
            "showArgs":layout.show_args,"showCategory":layout.show_category,"compactHint":layout.compact_hint}),
            case["output"],
            "{case}"
        );
    }
    for case in fixture["routing"].as_array().expect("routing") {
        let input = case["input"].as_str().expect("input");
        assert_eq!(
            json!({"query":slash_query(input),"run":should_run_completion(input)}),
            case["output"],
            "{input:?}"
        );
    }
}

fn render(query: &str, columns: u16, rows: u16, selected: usize, theme: &Theme) -> Buffer {
    let commands = CommandSearch::default().filter(query);
    let layout = PaletteLayout::new(columns, rows, commands.len(), selected);
    let area = Rect::new(0, 0, columns, layout.height(commands.len()));
    let mut buffer = Buffer::empty(area);
    CommandPalette {
        commands: &commands,
        query,
        layout,
        theme,
    }
    .render(area, &mut buffer);
    buffer
}
fn text(buffer: &Buffer) -> String {
    (buffer.area.y..buffer.area.bottom())
        .map(|y| {
            (buffer.area.x..buffer.area.right())
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn rendered_palette_centers_selection_and_adapts_columns_colors_and_empty_state() {
    let wide = render("", 120, 36, 10, &Theme::Dark);
    let screen = text(&wide);
    assert!(screen.contains("◈ Komutlar 15 sonuç"));
    assert!(screen.contains("❯ /fork"));
    assert!(screen.contains("Oturum"));
    assert!(screen.contains("11/15 · ↑↓"));
    assert_eq!(wide[(112, 8)].fg, Color::Rgb(0x67, 0xe8, 0xf9));
    assert_eq!(wide[(112, 8)].bg, Color::Rgb(0x12, 0x11, 0x1f));
    let medium = text(&render("mode", 74, 24, 0, &Theme::Light));
    assert!(medium.contains("[build|plan]"));
    assert_eq!(medium.matches("Ajan").count(), 1);
    let narrow = text(&render("mode", 73, 24, 0, &Theme::Dark));
    assert!(!narrow.contains("[build|plan]"));
    let empty = text(&render("zzzzzzz", 85, 24, 0, &Theme::Dark));
    assert!(empty.contains("sonuç yok"));
    assert!(empty.contains("Eşleşen komut yok."));
    assert!(empty.contains("esc ile vazgeç"));
    assert!(!empty.contains("1/0"));
    for width in 0..9 {
        for height in 0..9 {
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            let commands = CommandSearch::default().filter("");
            CommandPalette {
                commands: &commands,
                query: "",
                layout: PaletteLayout::new(width, height, commands.len(), 14),
                theme: &Theme::Dark,
            }
            .render(area, &mut buffer);
        }
    }
}
