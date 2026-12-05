#![allow(clippy::expect_used)]
use coded_cli::tui::geometry::Geometry;
use ratatui::layout::Rect;
use serde_json::{Value, json};
#[test]
fn sizing_intent_matches_executed_original_statements() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("geometry-fixtures.json")).expect("source cases");
    for case in cases {
        let g = Geometry::new(
            case["columns"].as_u64().expect("columns") as usize,
            case["rows"].as_u64().expect("rows") as usize,
            case["input"].as_str().expect("input"),
            case["modal"].as_bool().expect("modal"),
        );
        assert_eq!(json!(g), case["output"], "{case}");
    }
}
#[test]
fn physical_rectangles_stay_in_bounds_and_keep_input_after_short_completion() {
    for width in [0, 1, 12, 73, 80, 104, 120] {
        for height in [0, 1, 4, 12, 18, 24, 36, 80] {
            for text in ["", "/", "a\nb\nc\nd\ne\nf\ng"] {
                for modal in [false, true] {
                    let area = Rect::new(3, 7, width, height);
                    let g = Geometry::new(width as usize, height as usize, text, modal);
                    let fit = g.fit(area);
                    for rect in [fit.header, fit.body, fit.chat, fit.input, fit.status]
                        .into_iter()
                        .chain(fit.rail)
                    {
                        assert!(
                            rect.x >= area.x
                                && rect.y >= area.y
                                && rect.right() <= area.right()
                                && rect.bottom() <= area.bottom(),
                            "{area:?}: {g:?} {fit:?}"
                        );
                    }
                    assert!(fit.body.bottom() <= fit.input.y && fit.input.bottom() <= fit.status.y);
                    if modal {
                        assert_eq!(fit.input.height, 0);
                        assert!(fit.rail.is_none());
                    }
                }
            }
        }
    }
    let fit = Geometry::new(120, 36, "", false).fit(Rect::new(0, 0, 120, 36));
    assert_eq!(fit.chat.width, 83);
    assert_eq!(fit.rail.expect("rail").width, 36);
    assert_eq!(fit.input.height, 4);
    assert_eq!(fit.body.height, 28);
    let short = Geometry::new(80, 24, "/model", false).fit(Rect::new(0, 0, 80, 24));
    assert_eq!(short.input.bottom(), 23);
    assert_eq!(short.input.height, 4);
    assert_eq!(short.body.height, 10);
    assert_eq!(short.completion_rows, 6);
    let multiline = Geometry::new(80, 24, "a\nb\nc", false).fit(Rect::new(0, 0, 80, 24));
    assert_eq!(multiline.input.height, 6);
}
