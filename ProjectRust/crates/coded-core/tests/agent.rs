#![allow(clippy::expect_used)]
use coded_core::{
    ErrorCode,
    agent::{Agent, AgentEvent, AgentOptions, ChannelApproval},
    config, modes,
    providers::{ChatRequest, Provider, ProviderStream},
    types::{ChatMessage, PermissionAnswer, ProviderEvent, ToolCall, Usage},
};
use futures_util::StreamExt;
use serde_json::json;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

struct Scripted {
    turns: Mutex<VecDeque<Vec<ProviderEvent>>>,
    requests: Arc<Mutex<Vec<ChatRequest>>>,
}
impl Provider for Scripted {
    fn id(&self) -> &str {
        "test"
    }
    fn stream(&self, request: ChatRequest) -> ProviderStream<'_> {
        self.requests.lock().expect("requests").push(request);
        let events = self
            .turns
            .lock()
            .expect("script")
            .pop_front()
            .unwrap_or_default();
        Box::pin(futures_util::stream::iter(events.into_iter().map(Ok)))
    }
}
fn text(value: &str) -> ProviderEvent {
    ProviderEvent::Text {
        delta: value.into(),
    }
}
fn call(id: &str, name: &str, input: serde_json::Value) -> ProviderEvent {
    ProviderEvent::ToolCall {
        call: ToolCall {
            id: id.into(),
            name: name.into(),
            input: input.as_object().expect("input").clone(),
        },
    }
}
fn agent(
    root: &std::path::Path,
    mode: &str,
    turns: Vec<Vec<ProviderEvent>>,
) -> (Agent, Arc<Mutex<Vec<ChatRequest>>>) {
    let cfg = config::defaults().expect("config");
    let mode = modes::get_mode(&cfg, mode).expect("mode");
    let requests = Arc::new(Mutex::new(vec![]));
    let provider = Scripted {
        turns: Mutex::new(turns.into()),
        requests: requests.clone(),
    };
    let agent = Agent::new(
        Box::new(provider),
        AgentOptions {
            workspace: root.into(),
            provider_id: "test".into(),
            model: "test-1".into(),
            config: cfg,
            mode,
            confirm: None,
            yolo: false,
            auto_approve: false,
            context_window: None,
            messages: vec![],
            usage: Usage::default(),
            extra_instructions: None,
        },
    )
    .expect("agent");
    (agent, requests)
}

#[tokio::test]
async fn text_turn_and_cumulative_usage() {
    let root = tempfile::tempdir().expect("temp");
    let (mut agent, _) = agent(
        root.path(),
        "build",
        vec![
            vec![
                text("Hi "),
                text("there"),
                ProviderEvent::Usage {
                    usage: Usage {
                        input_tokens: Some(10),
                        output_tokens: Some(2),
                    },
                },
                ProviderEvent::Usage {
                    usage: Usage {
                        input_tokens: Some(8),
                        output_tokens: Some(1),
                    },
                },
            ],
            vec![
                text("Again"),
                ProviderEvent::Usage {
                    usage: Usage {
                        input_tokens: Some(5),
                        output_tokens: Some(1),
                    },
                },
            ],
        ],
    );
    let events = agent
        .run(" hello ", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(matches!(events.first(), Some(AgentEvent::TurnStart)));
    assert!(matches!(events.last(), Some(AgentEvent::TurnEnd { .. })));
    assert_eq!(agent.messages.len(), 2);
    assert_eq!(agent.messages[1].content(), "Hi there");
    assert_eq!(agent.usage().input_tokens, Some(10));
    agent
        .run("next", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(agent.usage().input_tokens, Some(15));
    assert!(!agent.is_busy());
}

#[tokio::test]
async fn read_tool_result_is_fed_back_and_duplicate_calls_are_removed() {
    let root = tempfile::tempdir().expect("temp");
    std::fs::write(root.path().join("hello.txt"), "hello world\n").expect("write");
    let event = call("c1", "read_file", json!({"path":"hello.txt"}));
    let (mut agent, requests) = agent(
        root.path(),
        "build",
        vec![vec![event.clone(), event], vec![text("It says hello.")]],
    );
    let events = agent
        .run("read it", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, AgentEvent::ToolEnd { .. }))
            .count(),
        1
    );
    assert!(events.iter().any(|e|matches!(e,AgentEvent::ToolEnd{result,..} if result.content.contains("hello world") && result.is_error!=Some(true))));
    let requests = requests.lock().expect("requests");
    assert_eq!(requests.len(), 2);
    assert!(
        matches!(&requests[1].messages[2],ChatMessage::Tool{result} if result.content.contains("hello world"))
    );
}

#[tokio::test]
async fn plan_denies_write_and_unknown_and_malformed_tools_are_results() {
    let root = tempfile::tempdir().expect("temp");
    let (mut agent, _) = agent(
        root.path(),
        "plan",
        vec![
            vec![
                call("w", "write_file", json!({"path":"new.txt","content":"x"})),
                call("u", "missing", json!({})),
                call("m", "read_file", json!({"__parse_error":"broken"})),
            ],
            vec![text("Cannot do that.")],
        ],
    );
    let events = agent
        .run("change", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(!root.path().join("new.txt").exists());
    assert!(events.iter().any(|e|matches!(e,AgentEvent::ToolEnd{result,..} if result.content.contains("Permission denied"))));
    assert!(events.iter().any(
        |e| matches!(e,AgentEvent::ToolEnd{result,..} if result.content.contains("Unknown tool"))
    ));
    assert!(events.iter().any(
        |e| matches!(e,AgentEvent::ToolEnd{result,..} if result.content.contains("valid JSON"))
    ));
}

#[tokio::test]
async fn pending_permission_cancellation_does_not_hang_or_execute() {
    let root = tempfile::tempdir().expect("temp");
    let cfg = config::defaults().expect("config");
    let mode = modes::get_mode(&cfg, "build").expect("mode");
    let requests = Arc::new(Mutex::new(vec![]));
    let provider = Scripted {
        turns: Mutex::new(
            vec![vec![call(
                "s",
                "run_command",
                json!({"command":"echo should-not-run"}),
            )]]
            .into(),
        ),
        requests,
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let mut agent = Agent::new(
        Box::new(provider),
        AgentOptions {
            workspace: root.path().into(),
            provider_id: "test".into(),
            model: "test".into(),
            config: cfg,
            mode,
            confirm: Some(Arc::new(ChannelApproval::new(tx))),
            yolo: false,
            auto_approve: false,
            context_window: None,
            messages: vec![],
            usage: Usage::default(),
            extra_instructions: None,
        },
    )
    .expect("agent");
    let cancel = CancellationToken::new();
    let mut operation = Box::pin(agent.run("run", cancel.clone()).collect::<Vec<_>>());
    let pending = tokio::select! {events=&mut operation=>panic!("premature completion {events:?}"),pending=rx.recv()=>pending.expect("permission")};
    assert_eq!(pending.request.tool, "run_command");
    cancel.cancel();
    let events = tokio::time::timeout(Duration::from_secs(1), operation)
        .await
        .expect("cancel deadline");
    assert!(
        events
            .iter()
            .any(|e| matches!(e,AgentEvent::ToolEnd{result,..} if result.is_error==Some(true)))
    );
    assert!(!agent.is_busy());
    drop(pending);
}

#[tokio::test]
async fn approval_runs_shell_and_returned_result_is_in_history() {
    let root = tempfile::tempdir().expect("temp");
    let cfg = config::defaults().expect("config");
    let mode = modes::get_mode(&cfg, "build").expect("mode");
    let requests = Arc::new(Mutex::new(vec![]));
    let provider = Scripted {
        turns: Mutex::new(
            vec![
                vec![call("s", "run_command", json!({"command":"echo coded-ok"}))],
                vec![text("Ran it.")],
            ]
            .into(),
        ),
        requests,
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let mut agent = Agent::new(
        Box::new(provider),
        AgentOptions {
            workspace: root.path().into(),
            provider_id: "test".into(),
            model: "test".into(),
            config: cfg,
            mode,
            confirm: Some(Arc::new(ChannelApproval::new(tx))),
            yolo: false,
            auto_approve: false,
            context_window: None,
            messages: vec![],
            usage: Usage::default(),
            extra_instructions: None,
        },
    )
    .expect("agent");
    let answer = tokio::spawn(async move {
        let pending = rx.recv().await.expect("permission");
        pending
            .answer
            .send(PermissionAnswer::Allow)
            .expect("answer");
    });
    let events = agent
        .run("run", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    answer.await.expect("answer task");
    assert!(events.iter().any(|e|matches!(
        e,
        AgentEvent::ToolEnd{result,..}
        if result.content.contains("coded-ok") && result.is_error!=Some(true)
            && result.metadata.as_ref().and_then(|m| m.get("permissionAudit"))
                == Some(&json!({"category":"shell","risk":"os-shell","scope":"once","decision":"approved-once"}))
    )));
}

#[tokio::test]
async fn empty_reply_and_max_steps_are_explicit_errors_and_reset_busy() {
    let root = tempfile::tempdir().expect("temp");
    let (mut agent, _) = agent(root.path(), "build", vec![vec![]]);
    let events = agent
        .run("hello", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e,AgentEvent::Error{error} if error.code==ErrorCode::Provider))
    );
    assert!(!agent.is_busy());
    let mut cfg = config::defaults().expect("config");
    cfg.limits.max_steps = 1;
    let mode = modes::get_mode(&cfg, "build").expect("mode");
    let provider = Scripted {
        turns: Mutex::new(vec![vec![call("r", "list_dir", json!({}))]].into()),
        requests: Arc::new(Mutex::new(vec![])),
    };
    let mut limited = Agent::new(
        Box::new(provider),
        AgentOptions {
            workspace: root.path().into(),
            provider_id: "test".into(),
            model: "test".into(),
            config: cfg,
            mode,
            confirm: None,
            yolo: false,
            auto_approve: false,
            context_window: None,
            messages: vec![],
            usage: Usage::default(),
            extra_instructions: None,
        },
    )
    .expect("agent");
    let events = limited
        .run("list", CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(events.iter().any(
        |e| matches!(e,AgentEvent::Error{error} if error.message.starts_with("Stopped after 1"))
    ));
}

#[tokio::test]
async fn dropping_stream_clears_busy_and_compaction_preserves_pairs() {
    let root = tempfile::tempdir().expect("temp");
    let (mut agent, _) = agent(root.path(), "build", vec![vec![text("unused")]]);
    {
        let mut stream = agent.run("start", CancellationToken::new());
        assert!(matches!(stream.next().await, Some(AgentEvent::TurnStart)));
    }
    assert!(!agent.is_busy());
    agent.messages = vec![
        ChatMessage::User {
            content: "old".into(),
        },
        ChatMessage::Assistant {
            content: "call".into(),
            tool_calls: Some(vec![]),
        },
        ChatMessage::Tool {
            result: coded_core::types::ToolResult {
                tool_call_id: "orphan".into(),
                name: "read_file".into(),
                content: "x".into(),
                is_error: None,
                metadata: None,
            },
        },
        ChatMessage::User {
            content: "recent".into(),
        },
    ];
    assert_eq!(agent.retain_recent(2), 1);
    assert_eq!(agent.messages[0].content(), "recent");
}
