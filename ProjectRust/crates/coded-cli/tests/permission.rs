#![allow(clippy::expect_used)]
use coded_cli::tui::{
    diff,
    permission::{self, Action, PermissionUi},
};
use coded_core::types::{PermissionCategory, PermissionRequest};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::{Color, Modifier};
use serde_json::{Value, json};
fn fixture() -> Value {
    serde_json::from_str(include_str!("permission-fixtures.json")).expect("source fixture")
}
fn make_request(warning: Option<String>, preview: bool) -> PermissionRequest {
    PermissionRequest {
        tool: "run_command".into(),
        category: PermissionCategory::Shell,
        input: if preview {
            serde_json::from_value(json!({"command":"printf safe"})).expect("input")
        } else {
            Default::default()
        },
        summary: "Run: printf safe".into(),
        warning,
        diff: None,
        reason: None,
    }
}
fn event(value: &Value) -> Option<KeyEvent> {
    let k = &value["key"];
    let code = if k["return"] == true {
        KeyCode::Enter
    } else if k["escape"] == true {
        KeyCode::Esc
    } else if k["backspace"] == true {
        KeyCode::Backspace
    } else if k["delete"] == true {
        KeyCode::Delete
    } else if k["upArrow"] == true {
        KeyCode::Up
    } else if k["downArrow"] == true {
        KeyCode::Down
    } else if k["pageUp"] == true {
        KeyCode::PageUp
    } else if k["pageDown"] == true {
        KeyCode::PageDown
    } else {
        let text = value["input"].as_str().expect("input");
        if text.chars().count() != 1 {
            return None;
        }
        KeyCode::Char(text.chars().next().expect("character"))
    };
    Some(KeyEvent::new(
        code,
        if k["ctrl"] == true {
            KeyModifiers::CONTROL
        } else {
            KeyModifiers::NONE
        },
    ))
}
#[test]
fn approval_keys_and_typed_confirmations_match_original_callback() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let request = make_request(
            case["warning"].as_str().map(str::to_owned),
            case["preview"] == true,
        );
        let mut ui = PermissionUi::new(&request);
        let mut answer = Value::Null;
        let mut reviews = 0;
        for (value, expected) in case["events"]
            .as_array()
            .expect("events")
            .iter()
            .zip(case["trace"].as_array().expect("trace"))
        {
            let action = if let Some(key) = event(value) {
                ui.key(&request, case["rows"].as_u64().expect("rows") as usize, key)
            } else {
                if permission::dangerous(&request) {
                    ui.paste(value["input"].as_str().expect("paste"));
                }
                Action::None
            };
            match action {
                Action::Answer(a) => answer = json!(a),
                Action::Review => reviews += 1,
                Action::None => {}
            }
            assert_eq!(
                json!({"offset":ui.offset,"expanded":ui.expanded,"typed":ui.typed,"answer":answer,"reviews":reviews}),
                *expected,
                "{case}\nevent {value}"
            );
        }
    }
}
#[test]
fn parsed_diff_and_paired_word_changes_match_original() {
    for case in fixture()["diffs"].as_array().expect("diffs") {
        let input = case["input"].as_str().expect("diff");
        let rows = diff::parse(input);
        assert_eq!(json!(rows), case["rows"], "{case}");
        assert_eq!(json!(diff::pair(&rows)), case["paired"], "{case}");
        let view = diff::View::new(input);
        assert_eq!(view.row_count(), rows.len());
        assert_eq!(
            view.render(0, 12, [Color::Gray, Color::Green, Color::Red, Color::White]),
            diff::render(
                input,
                0,
                12,
                [Color::Gray, Color::Green, Color::Red, Color::White]
            )
        );
    }
    let rendered = diff::render(
        "@@ -10 +10 @@\n-same old end\n+same new end",
        0,
        12,
        [Color::Gray, Color::Green, Color::Red, Color::White],
    );
    assert!(
        rendered
            .iter()
            .flat_map(|line| &line.spans)
            .any(|s| s.content == "old"
                && s.style.add_modifier.contains(Modifier::REVERSED)
                && s.style.fg == Some(Color::Red))
    );
    assert!(
        rendered
            .iter()
            .flat_map(|line| &line.spans)
            .any(|s| s.content == "new"
                && s.style.add_modifier.contains(Modifier::REVERSED)
                && s.style.fg == Some(Color::Green))
    );
    let input = (0..30)
        .map(|i| format!("+line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let text = |lines: Vec<ratatui::text::Line<'static>>| {
        lines
            .into_iter()
            .map(|l| {
                l.spans
                    .into_iter()
                    .map(|s| s.content.into_owned())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let first = text(diff::render(&input, 0, 12, [Color::Gray; 4]));
    assert!(first.contains("[+] 18 satır daha"));
    let next = text(diff::render(&input, 12, 12, [Color::Gray; 4]));
    assert!(next.contains("↑ 12 satır daha") && next.contains("[+] 6 satır daha"));
}
#[test]
fn review_payload_is_separate_and_new_requests_reset_ui() {
    for case in fixture()["localization"].as_array().expect("localization") {
        let input = case["input"].as_str().expect("input");
        assert_eq!(
            permission::localize_summary(input),
            case["summary"].as_str().expect("summary")
        );
        assert_eq!(
            permission::localize_reason(input),
            case["reason"].as_str().expect("reason")
        );
        assert_eq!(
            permission::localize_warning(input),
            case["warning"].as_str().expect("warning")
        );
    }
    let mut request = make_request(Some("danger".into()), true);
    assert_eq!(
        permission::review_body(&request),
        "Run: printf safe\n\n{\n  \"command\": \"printf safe\"\n}\n"
    );
    request.diff = Some("original diff\n".into());
    assert_eq!(permission::review_body(&request), "original diff\n");
    let mut ui = PermissionUi::new(&request);
    ui.paste("yes");
    ui.expanded = true;
    ui.offset = 100;
    let reset = PermissionUi::new(&request);
    assert!(reset.typed.is_empty() && !reset.expanded && reset.offset == 0);
    let no_preview = make_request(None, false);
    assert!(!permission::can_preview(&no_preview));
}
