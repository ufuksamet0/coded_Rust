#![allow(clippy::expect_used)]
use coded_cli::tui::{
    transcript::{Item, ToolItem},
    window,
};
use coded_core::types::ToolResult;
use serde_json::{Value, json};
fn fixture() -> Value {
    serde_json::from_str(include_str!("window-fixtures.json")).expect("source fixture")
}
fn item(value: &Value) -> Option<Item> {
    let text = || value["text"].as_str().expect("text").to_owned();
    Some(match value["type"].as_str().expect("type") {
        "banner" => return None,
        "user" => Item::User {
            text: text(),
            at: None,
        },
        "assistant" => Item::Assistant {
            text: text(),
            at: None,
        },
        "notice" => Item::Notice(text()),
        "error" => Item::Error {
            text: text(),
            hint: None,
        },
        "tool" => {
            let mut metadata = serde_json::Map::new();
            if let Some(diff) = value.get("diff") {
                metadata.insert("diff".into(), diff.clone());
            }
            Item::Tool(ToolItem::new(
                &ToolResult {
                    tool_call_id: "fixture".into(),
                    name: value["name"].as_str().expect("name").into(),
                    content: value["output"].as_str().unwrap_or("").into(),
                    is_error: None,
                    metadata: Some(metadata),
                },
                None,
                None,
            ))
        }
        _ => panic!("unexpected type"),
    })
}
fn n(value: &Value) -> usize {
    value.as_u64().expect("number") as usize
}
#[test]
fn estimates_windows_and_tail_match_executed_original_layout() {
    let f = fixture();
    for case in f["estimates"].as_array().expect("estimates") {
        let actual =
            item(&case["item"]).map_or(6, |item| window::estimate_height(&item, n(&case["width"])));
        assert_eq!(actual, n(&case["output"]), "{case}");
    }
    let datasets: Vec<Vec<Item>> = f["datasets"]
        .as_array()
        .expect("datasets")
        .iter()
        .map(|dataset| {
            dataset
                .as_array()
                .expect("array")
                .iter()
                .filter_map(item)
                .collect()
        })
        .collect();
    for case in f["windows"].as_array().expect("windows") {
        assert_eq!(
            json!(window::items(
                &datasets[n(&case["dataset"])],
                n(&case["width"]),
                n(&case["height"]),
                n(&case["back"])
            )),
            case["output"],
            "{case}"
        );
    }
    for case in f["tails"].as_array().expect("tails") {
        assert_eq!(
            window::estimate_tail(
                &datasets[n(&case["dataset"])],
                n(&case["width"]),
                n(&case["limit"])
            ),
            n(&case["output"]),
            "{case}"
        );
    }
}
#[test]
fn selector_only_visits_needed_tail_and_handles_overscroll() {
    let mut visited = Vec::new();
    let selected = window::select(1_000_000, 20, 0, |index| {
        visited.push(index);
        5
    });
    assert_eq!(selected.start, 999_996);
    assert_eq!(visited.len(), 5);
    assert_eq!(visited[0], 999_999);
    let empty = window::select(2, 20, usize::MAX, |_| {
        panic!("no estimation on empty range")
    });
    assert_eq!(empty.end, 0);
    assert!(!empty.scrolled);
    let huge = window::select(2, 0, 0, |_| usize::MAX);
    assert_eq!(huge.start, 1);
    assert_eq!(huge.end, 2);
    assert_eq!(window::wrap_count("\u{1b}[31m😀\u{1b}[0m", 1), 1);
}
