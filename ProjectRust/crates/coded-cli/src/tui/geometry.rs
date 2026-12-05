//! Source dashboard sizing intent plus bounded physical terminal rectangles.
use ratatui::layout::Rect;
use serde::Serialize;
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Geometry {
    pub sidebar_visible: bool,
    pub composer_lines: usize,
    pub mention_active: bool,
    pub composer_height: usize,
    pub reserved: usize,
    pub main_height: usize,
    pub pane_width: usize,
    pub inner_width: usize,
}
impl Geometry {
    pub fn new(columns: usize, rows: usize, input: &str, modal: bool) -> Self {
        let sidebar_visible = columns >= 104 && rows >= 26 && !modal;
        let composer_lines = input.split('\n').count().clamp(1, 6);
        let mention_active =
            super::files::mention(input).is_some() || super::commands::slash_query(input).is_some();
        let composer_height = 3 + composer_lines + if mention_active { 18 } else { 0 };
        let reserved = if modal { 0 } else { composer_height };
        let main_height = rows.saturating_sub(4 + reserved).max(10);
        let pane_width = columns.saturating_sub(if sidebar_visible { 37 } else { 0 });
        Self {
            sidebar_visible,
            composer_lines,
            mention_active,
            composer_height,
            reserved,
            main_height,
            pane_width,
            inner_width: pane_width.saturating_sub(2).max(24),
        }
    }
    pub fn fit(&self, area: Rect) -> Areas {
        let header_h = 3.min(area.height.saturating_sub(1));
        let status_h = u16::from(area.height > 0);
        let available = area.height.saturating_sub(header_h + status_h);
        let base = if self.reserved == 0 {
            0
        } else {
            (self.composer_lines as u16 + 3).min(available)
        };
        let minimum_body = available.saturating_sub(base).min(10);
        let extra = if self.mention_active && self.reserved > 0 {
            18.min(available.saturating_sub(base + minimum_body))
        } else {
            0
        };
        let body_h = available.saturating_sub(base + extra);
        let header = Rect::new(area.x, area.y, area.width, header_h);
        let body = Rect::new(area.x, area.y + header_h, area.width, body_h);
        let input = Rect::new(area.x, area.y + header_h + body_h + extra, area.width, base);
        let status = Rect::new(
            area.x,
            area.bottom().saturating_sub(status_h),
            area.width,
            status_h,
        );
        let (chat, rail) = if self.sidebar_visible && area.width >= 37 {
            (
                Rect::new(body.x, body.y, body.width - 37, body.height),
                Some(Rect::new(body.right() - 36, body.y, 36, body.height)),
            )
        } else {
            (body, None)
        };
        Areas {
            header,
            body,
            chat,
            rail,
            input,
            status,
            completion_rows: extra,
        }
    }
}
#[derive(Debug)]
pub struct Areas {
    pub header: Rect,
    pub body: Rect,
    pub chat: Rect,
    pub rail: Option<Rect>,
    pub input: Rect,
    pub status: Rect,
    pub completion_rows: u16,
}
