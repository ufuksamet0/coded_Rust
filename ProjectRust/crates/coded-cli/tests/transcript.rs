#![allow(clippy::expect_used)]
use coded_cli::tui::{
    markdown::MarkdownCache,
    transcript::{self, Item, Timeline, ToolItem},
};
use coded_core::{
    config::Theme,
    types::{ChatMessage, ToolCall, ToolResult},
};
use ratatui::{
    style::{Color, Modifier},
    text::Line,
};
use serde_json::{Value, json};
fn fixture() -> Value {
    serde_json::from_str(include_str!("transcript-fixtures.json")).expect("source fixtures")
}
fn text(lines: &[Line<'_>]) -> String {
    lines
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
#[test]
fn summaries_statistics_and_details_match_executed_original() {
    let f = fixture();
    for case in f["calls"].as_array().expect("calls") {
        let call: ToolCall = serde_json::from_value(case["call"].clone()).expect("call");
        assert_eq!(
            transcript::summarize_call(&call),
            case["summary"].as_str().expect("summary"),
            "{case}"
        );
    }
    for case in f["tools"].as_array().expect("tools") {
        let result: ToolResult = serde_json::from_value(case["result"].clone()).expect("result");
        let call: ToolCall = serde_json::from_value(case["call"].clone()).expect("call");
        let item = ToolItem::new(&result, Some(&call), Some(1700000123000));
        let actual = serde_json::to_value(&item).expect("item");
        for (key, expected) in case["item"].as_object().expect("object") {
            if expected.is_number() {
                assert_eq!(actual[key].as_f64(), expected.as_f64(), "{key}: {case}");
            } else {
                assert_eq!(actual[key], *expected, "{key}: {case}");
            }
        }
        assert_eq!(
            actual.as_object().expect("object").len(),
            case["item"].as_object().expect("expected").len()
        );
        for (name, verbose) in [("compact", false), ("verbose", true)] {
            let actual = item
                .detail(verbose)
                .map(|detail| json!(detail))
                .unwrap_or(Value::Null);
            assert_eq!(actual, case[name], "{name}: {case}");
        }
    }
    for case in f["clips"].as_array().expect("clips") {
        assert_eq!(
            json!(transcript::clip_lines(
                case["input"].as_str().expect("text"),
                case["limit"].as_u64().expect("limit") as usize
            )),
            case["output"]
        );
    }
    for case in f["stripped"].as_array().expect("stripped") {
        assert_eq!(
            transcript::strip_command_header(case["input"].as_str().expect("text")),
            case["output"].as_str().expect("output")
        );
    }
    for case in f["durations"].as_array().expect("durations") {
        assert_eq!(
            transcript::format_duration(case["input"].as_f64().expect("duration")),
            case["output"].as_str().expect("output"),
            "{case}"
        );
    }
}
#[test]
fn timeline_preserves_notice_order_call_metadata_and_resume_details() {
    let call: ToolCall = serde_json::from_value(
        json!({"id":"tool","name":"write_file","input":{"path":"review.txt"}}),
    )
    .expect("call");
    let result:ToolResult=serde_json::from_value(json!({"toolCallId":"tool","name":"write_file","content":"written","metadata":{"diff":"@@ -1 +1 @@\n-old\n+new","added":1,"removed":1,"durationMs":1250}})).expect("result");
    let messages = vec![
        ChatMessage::User {
            content: "write".into(),
        },
        ChatMessage::Assistant {
            content: "\u{feff}  ".into(),
            tool_calls: Some(vec![call.clone()]),
        },
        ChatMessage::Tool {
            result: result.clone(),
        },
        ChatMessage::Assistant {
            content: "done".into(),
            tool_calls: None,
        },
    ];
    let resumed = Timeline::from_messages(&messages);
    assert_eq!(resumed.items.len(), 3);
    let Item::Tool(tool) = &resumed.items[1] else {
        panic!("tool")
    };
    assert_eq!(tool.summary, "Yaz review.txt");
    assert_eq!(tool.stats.as_deref(), Some("+1 −1"));
    assert!(tool.diff.is_some() && tool.at.is_none());
    let mut timeline = Timeline::default();
    timeline.message(messages[0].clone(), Some(1));
    timeline.notice("between".into());
    timeline.tool(&result, &call, 2);
    timeline.error("failed".into(), Some("hint".into()));
    assert!(matches!(
        &timeline.items[..],
        [
            Item::User { .. },
            Item::Notice(_),
            Item::Tool(_),
            Item::Error { .. }
        ]
    ));
    assert_eq!(transcript::clock(Some(1)).len(), 5);
}
#[test]
fn rendered_cards_show_clipping_error_diff_and_verbose_styles() {
    let colors = [
        Color::Magenta,
        Color::White,
        Color::Gray,
        Color::DarkGray,
        Color::Blue,
        Color::Green,
        Color::Red,
    ];
    let render = |item: &Item, verbose, width| {
        transcript::render_item(
            item,
            width,
            colors,
            &Theme::Dark,
            false,
            verbose,
            &mut MarkdownCache::default(),
        )
    };
    let user = render(
        &Item::User {
            text: "İstanbul 😀\nsecond line".into(),
            at: Some(1),
        },
        false,
        30,
    );
    assert!(
        text(&user).contains("▣ Sen")
            && text(&user).contains("╭")
            && text(&user).contains("second line")
    );
    assert!(user.iter().all(|line| line.width() <= 30));
    let result:ToolResult=serde_json::from_value(json!({"toolCallId":"x","name":"run_command","content":"$ command\nexit code: 0\n\n1\n2\n3\n4\n5\n6","metadata":{"exitCode":0,"durationMs":1250}})).expect("tool");
    let tool = Item::Tool(ToolItem::new(&result, None, Some(1)));
    let compact = text(&render(&tool, false, 80));
    assert!(
        compact.contains("çıkış 0 · 1.3s")
            && compact.contains("… 2 satır daha · alt+d")
            && !compact.contains("$ command")
    );
    let verbose = text(&render(&tool, true, 80));
    assert!(verbose.contains("6") && !verbose.contains("satır daha"));
    let mut failed = result.clone();
    failed.is_error = Some(true);
    let error_lines = render(&Item::Tool(ToolItem::new(&failed, None, None)), false, 80);
    assert!(text(&error_lines).contains("$ command"));
    assert!(
        error_lines
            .iter()
            .flat_map(|l| &l.spans)
            .any(|s| s.style.fg == Some(Color::Red))
    );
    let error = render(
        &Item::Error {
            text: "failure".into(),
            hint: Some("recovery hint".into()),
        },
        false,
        30,
    );
    assert!(text(&error).contains("Hata") && text(&error).contains("recovery hint"));
    let result:ToolResult=serde_json::from_value(json!({"toolCallId":"d","name":"write_file","content":"written","metadata":{"diff":"@@ -1 +1 @@\n-same old end\n+same new end"}})).expect("diff");
    let lines = render(&Item::Tool(ToolItem::new(&result, None, None)), false, 80);
    assert!(!text(&lines).contains("written"));
    assert!(
        lines
            .iter()
            .flat_map(|l| &l.spans)
            .any(|s| s.content == "new" && s.style.add_modifier.contains(Modifier::REVERSED))
    );
    for width in [0, 1, 2, 3, 8] {
        let _ = render(&tool, false, width);
    }
}
#[test]
fn running_card_elapsed_animation_and_borders_match_source_helpers() {
    let f = fixture();
    for case in f["elapsed"].as_array().expect("elapsed") {
        assert_eq!(
            transcript::format_elapsed(case["input"].as_f64().expect("ms")),
            case["output"].as_str().expect("formatted")
        );
    }
    for case in f["animation"].as_array().expect("animation") {
        let tick = case["tick"].as_u64().expect("tick");
        assert_eq!(
            transcript::spinner(tick).to_string(),
            case["spinner"].as_str().expect("spinner")
        );
        assert_eq!(
            transcript::progress(tick) as u64,
            case["progress"].as_u64().expect("progress")
        );
    }
    let lines = transcript::render_running(
        "$ sleep 1",
        1250.0,
        120,
        40,
        [Color::Magenta, Color::White, Color::Gray, Color::Blue],
    );
    let content = text(&lines);
    assert!(content.contains("$ sleep 1") && content.contains("1.3s") && content.contains("▰▱▱▱"));
    assert!(lines.iter().all(|line| line.width() <= 40));
    assert!(content.contains('╭') && content.contains('╯'));
}
