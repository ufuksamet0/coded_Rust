#![allow(clippy::expect_used)]
use coded_cli::args::parse_args;
use serde_json::Value;

#[test]
fn arguments_match_original_typescript_parser() {
    let fixtures: Value =
        serde_json::from_str(include_str!("argument-fixtures.json")).expect("fixtures");
    for fixture in fixtures.as_array().expect("array") {
        let args: Vec<String> = serde_json::from_value(fixture["args"].clone()).expect("args");
        match parse_args(&args) {
            Ok(options) => assert_eq!(
                serde_json::to_value(options).expect("json"),
                fixture["options"],
                "args={args:?}"
            ),
            Err(error) => assert_eq!(Value::String(error), fixture["error"], "args={args:?}"),
        }
    }
}
