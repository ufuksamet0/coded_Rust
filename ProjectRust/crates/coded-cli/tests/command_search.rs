#![allow(clippy::expect_used)]
use coded_cli::tui::commands::{COMMANDS, CommandSearch};
use serde_json::Value;

#[test]
fn command_metadata_and_ranking_match_executed_original_fuse_oracle() {
    let fixture: Value =
        serde_json::from_str(include_str!("command-fixtures.json")).expect("oracle");
    for (original, rust) in fixture["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .zip(COMMANDS)
    {
        assert_eq!(original["name"], rust.name);
        assert_eq!(original["category"], rust.category);
        assert_eq!(original["description"], rust.description);
        assert_eq!(original["args"].as_str().unwrap_or(""), rust.args);
        assert_eq!(original["keywords"], serde_json::json!(rust.keywords));
    }
    assert_eq!(
        fixture["commands"].as_array().expect("commands").len(),
        COMMANDS.len()
    );
    let mut search = CommandSearch::default();
    for phase in fixture["phases"].as_array().expect("phases") {
        for name in phase["used"].as_array().expect("used") {
            search.mark_used(name.as_str().expect("name"));
        }
        for row in phase["cases"].as_array().expect("cases") {
            let query = row["query"].as_str().expect("query");
            let actual: Vec<_> = search
                .filter(query)
                .iter()
                .map(|command| command.name)
                .collect();
            assert_eq!(
                serde_json::json!(actual),
                row["output"],
                "query: {query:?}; phase: {}",
                phase["used"]
            );
        }
    }
}
