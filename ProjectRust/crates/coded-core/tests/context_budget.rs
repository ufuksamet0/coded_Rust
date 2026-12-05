#![allow(clippy::expect_used)]
use coded_core::{
    agent::{Agent, AgentOptions},
    config, modes,
    providers::{ChatRequest, Provider, ProviderStream},
    types::{ChatMessage, Usage},
};
use serde_json::Value;

struct NoRequests;
impl Provider for NoRequests {
    fn id(&self) -> &str {
        "fixture"
    }
    fn stream(&self, _: ChatRequest) -> ProviderStream<'_> {
        panic!("Context-only tests must never request a provider")
    }
}
fn agent(messages: Vec<ChatMessage>, window: u64) -> Agent {
    let config = config::defaults().expect("defaults");
    let mode = modes::get_mode(&config, "build").expect("mode");
    Agent::new(
        Box::new(NoRequests),
        AgentOptions {
            workspace: "fixture-context-only".into(),
            provider_id: "fixture".into(),
            model: "fixture/model".into(),
            config,
            mode,
            confirm: None,
            yolo: false,
            auto_approve: false,
            context_window: Some(window),
            messages,
            usage: Usage {
                input_tokens: Some(23),
                output_tokens: Some(8),
            },
            extra_instructions: None,
        },
    )
    .expect("agent")
}
fn unpack(value: &Value) -> Value {
    match value {
        Value::Object(fields) if fields.len() == 1 && fields.contains_key("$runs") => {
            let mut text = String::new();
            for run in fields["$runs"].as_array().expect("runs") {
                text.push_str(
                    &run[0]
                        .as_str()
                        .expect("character")
                        .repeat(run[1].as_u64().expect("count") as usize),
                );
            }
            Value::String(text)
        }
        Value::Object(fields) => {
            Value::Object(fields.iter().map(|(k, v)| (k.clone(), unpack(v))).collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(unpack).collect()),
        _ => value.clone(),
    }
}
#[test]
fn context_budget_matches_original_without_mutating_saved_history() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../docs/evidence/original-context.json"))
            .expect("source fixture");
    for (index, case) in fixture["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .enumerate()
    {
        let original = unpack(&case["messages"]);
        let messages: Vec<ChatMessage> =
            serde_json::from_value(original.clone()).expect("messages");
        let instance = agent(messages, case["window"].as_u64().expect("window"));
        let system = unpack(&case["system"]);
        let prepared = instance.prepare_messages(system.as_str().expect("system"));
        assert_eq!(
            serde_json::to_value(prepared).expect("prepared"),
            unpack(&case["expected"]),
            "source case {index}"
        );
        assert_eq!(
            serde_json::to_value(&instance.messages).expect("history"),
            original,
            "history {index}"
        );
        assert_eq!(
            instance.usage(),
            Usage {
                input_tokens: Some(23),
                output_tokens: Some(8)
            }
        );
    }
}
#[test]
fn retain_recent_preserves_source_suffixes_and_removes_leading_orphans() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../docs/evidence/original-context.json"))
            .expect("source fixture");
    for (index, case) in fixture["retained"]
        .as_array()
        .expect("cases")
        .iter()
        .enumerate()
    {
        let mut instance = agent(
            serde_json::from_value(unpack(&case["messages"])).expect("messages"),
            128000,
        );
        let count = case["count"].as_u64().expect("count") as usize;
        let retained = instance.retain_recent(count);
        let mut expected: Vec<ChatMessage> =
            serde_json::from_value(unpack(&case["expected"])).expect("expected");
        if count == 0 {
            expected.clear();
        }
        // Repair the original early-return defect for already-short orphan history.
        while matches!(expected.first(), Some(ChatMessage::Tool { .. })) {
            expected.remove(0);
        }
        assert_eq!(retained, expected.len(), "retention {index}");
        assert_eq!(instance.messages, expected, "retention {index}");
        assert_eq!(
            serde_json::to_value(instance.usage()).expect("usage"),
            case["usage"]
        );
    }
}
#[test]
#[ignore = "Isolated memory workload, measured explicitly with the host process resource tool"]
fn context_preparation_large_history_workload() {
    let messages = (0..60)
        .map(|_| ChatMessage::User {
            content: "x".repeat(512 * 1024),
        })
        .collect();
    let instance = agent(messages, 128000);
    let prepared = instance.prepare_messages("system");
    assert_eq!(prepared.len(), 2);
    assert_eq!(prepared[0].content().len(), 512 * 1024);
    assert_eq!(instance.messages.len(), 60);
    std::hint::black_box(prepared);
}
