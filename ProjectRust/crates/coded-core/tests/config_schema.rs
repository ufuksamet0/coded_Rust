#![allow(clippy::expect_used)]
use coded_core::config;
use serde_json::{Value, json};

fn numeric_json(value: &mut Value) {
    match value {
        Value::Number(number) => *value = json!(number.as_f64().expect("JSON number")),
        Value::Array(items) => items.iter_mut().for_each(numeric_json),
        Value::Object(fields) => fields.values_mut().for_each(numeric_json),
        _ => {}
    }
}

#[test]
fn config_schema_and_merge_match_executed_original_cases() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../docs/evidence/original-config-validation.json"
    ))
    .expect("source fixture");
    let mut failures = vec![];
    for (index, case) in fixture["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .enumerate()
    {
        let layer: Value =
            serde_json::from_str(case["raw"].as_str().expect("raw JSON")).expect("JSON");
        let mut base = config::defaults().expect("defaults");
        base.providers.clear();
        let result = config::merge_layer(base, &layer);
        let valid = case["valid"].as_bool().expect("valid");
        if result.is_ok() != valid {
            failures.push(format!(
                "case {index}: {} expected valid={valid}",
                case["raw"]
            ));
        } else if let Ok(config) = result {
            let mut actual = serde_json::to_value(config).expect("serialize");
            if let Some(modes) = actual.get_mut("modes").and_then(Value::as_object_mut) {
                // Runtime mode identity is assigned from the record key, not config fields.
                for mode in modes.values_mut() {
                    mode.as_object_mut().expect("mode").remove("id");
                }
            }
            let mut expected = case["merged"].clone();
            numeric_json(&mut actual);
            numeric_json(&mut expected);
            if actual != expected {
                failures.push(format!("case {index}: merged value differs"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn config_settings_keep_unknown_nulls_and_reject_invalid_writes_atomically() {
    let dir = tempfile::tempdir().expect("isolated home");
    let env = config::ConfigEnvironment::isolated(dir.path().into(), dir.path().into());
    std::fs::create_dir_all(env.config_dir()).expect("config dir");
    let path = env.config_dir().join("config.json");
    let original = json!({"future":null,"ui":{"future":null},"providers":{"custom":{"future":{"nested":null}}},"modes":{"review":{"name":"Review","future":null}},"maxTokens":12.0});
    std::fs::write(&path, original.to_string()).expect("write fixture");
    config::save_theme(&env, config::Theme::Light).expect("save theme with unknown nulls");
    let saved: Value = serde_json::from_slice(&std::fs::read(&path).expect("read")).expect("JSON");
    assert_eq!(
        saved["providers"]["custom"]["future"],
        json!({"nested":null})
    );
    assert!(saved["ui"].as_object().expect("ui").contains_key("future"));
    assert_eq!(
        config::load_global(&env).expect("load").max_tokens,
        Some(12)
    );
    let before = std::fs::read(&path).expect("before");
    assert!(
        config::update_global(&env, |root| {
            root.insert("ui".into(), json!({"showTokenUsage":"not a boolean"}));
            Ok(())
        })
        .is_err()
    );
    assert_eq!(std::fs::read(&path).expect("after"), before);
}

#[test]
fn config_numbers_follow_binary64_and_report_unrepresentable_counters() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../docs/evidence/original-config-validation.json"
    ))
    .expect("fixture");
    let observations = fixture["wideNumericObservations"]
        .as_array()
        .expect("wide numeric observations");
    let raw = observations[0]["raw"].as_str().expect("raw");
    let layer: Value = serde_json::from_str(raw).expect("JSON integer");
    let config = config::merge_layer(config::defaults().expect("defaults"), &layer)
        .expect("binary64 rounding");
    assert_eq!(config.max_tokens, Some(9_007_199_254_740_992));
    assert_eq!(
        config.max_tokens,
        observations[0]["parsed"]["maxTokens"].as_u64()
    );
    let oversized: Value =
        serde_json::from_str(observations[1]["raw"].as_str().expect("raw")).expect("JSON number");
    let error = config::merge_layer(config::defaults().expect("defaults"), &oversized)
        .expect_err("counter cannot represent 1e20");
    assert_eq!(error.code, coded_core::ErrorCode::Config);
    assert!(error.message.contains("maxTokens"));
}
