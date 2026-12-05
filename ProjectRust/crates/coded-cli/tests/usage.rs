#![allow(clippy::expect_used)]
use coded_cli::tui::usage::{self, UsageTracker};
use coded_core::types::Usage;
use serde_json::Value;
fn fixture() -> Value {
    serde_json::from_str(include_str!("usage-fixtures.json")).expect("original fixture")
}
fn number(v: &Value) -> u64 {
    v.as_u64().expect("integer")
}
fn tokens(v: &Value) -> Usage {
    serde_json::from_value(v.clone()).expect("usage")
}
#[test]
fn formatting_costs_bars_and_sparks_match_executed_original() {
    let f = fixture();
    for case in f["tokens"].as_array().expect("tokens") {
        assert_eq!(
            usage::format_tokens(number(&case["input"])),
            case["output"].as_str().expect("text"),
            "{case}"
        );
    }
    for case in f["costs"].as_array().expect("costs") {
        assert_eq!(
            format!(
                "{:016x}",
                usage::estimate_cost(
                    case["model"].as_str().expect("model"),
                    tokens(&case["usage"])
                )
                .to_bits()
            ),
            case["outputBits"]
                .as_str()
                .expect("exact original double bits"),
            "{case}"
        );
    }
    for case in f["bars"].as_array().expect("bars") {
        let used = number(&case["used"]);
        let budget = number(&case["budget"]);
        assert_eq!(
            usage::context_bar(used, budget, number(&case["width"]) as usize),
            case["output"].as_str().expect("bar")
        );
        assert_eq!(usage::percentage(used, budget), number(&case["percentage"]));
    }
    for case in f["sparks"].as_array().expect("sparks") {
        let values: Vec<_> = case["input"]
            .as_array()
            .expect("values")
            .iter()
            .map(number)
            .collect();
        assert_eq!(
            usage::sparkline(&values),
            case["output"].as_str().expect("spark")
        );
    }
}
#[test]
fn summaries_match_original_and_turn_deltas_recover_from_reset() {
    let f = fixture();
    for case in f["summaries"].as_array().expect("summaries") {
        let mut tracker = UsageTracker::default();
        // Each source fixture supplies per-turn deltas; independent zero-based
        // turns reconstruct that same history through the actual event tracker.
        for turn in case["history"].as_array().expect("history") {
            tracker.start(Usage::default());
            tracker.finish(tokens(turn));
        }
        assert_eq!(
            tracker.summary(
                case["model"].as_str().expect("model"),
                tokens(&case["usage"])
            ),
            case["output"].as_str().expect("summary"),
            "{case}"
        );
    }
    let mut tracker = UsageTracker::default();
    tracker.start(Usage {
        input_tokens: Some(10),
        output_tokens: Some(10),
    });
    tracker.finish(Usage {
        input_tokens: Some(8),
        output_tokens: Some(3),
    });
    tracker.start(Usage::default());
    tracker.finish(Usage {
        input_tokens: Some(10),
        output_tokens: Some(20),
    });
    assert!(
        tracker
            .summary("fixture/test", Usage::default())
            .ends_with("per-turn output ▁█")
    );
    assert_eq!(
        usage::total(Usage {
            input_tokens: Some(u64::MAX),
            output_tokens: Some(1)
        }),
        u64::MAX
    );
    assert!(!usage::format_tokens(u64::MAX).is_empty());
}
#[test]
fn throughput_uses_original_utf16_and_updates_only_on_text() {
    for case in fixture()["rates"].as_array().expect("rates") {
        let mut tracker = UsageTracker::default();
        tracker.start(Usage::default());
        assert_eq!(tracker.rate(), 0);
        for delta in case["deltas"].as_array().expect("deltas") {
            tracker.text(
                delta.as_str().expect("delta"),
                number(&case["elapsedMs"]) as f64 / 1000.0,
            );
        }
        assert_eq!(tracker.rate(), number(&case["output"]), "{case}");
        tracker.finish(Usage::default());
        assert_eq!(tracker.rate(), number(&case["output"]));
        tracker.start(Usage::default());
        assert_eq!(tracker.rate(), 0);
    }
}
