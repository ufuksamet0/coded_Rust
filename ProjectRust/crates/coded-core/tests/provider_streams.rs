#![allow(clippy::expect_used)]
use coded_core::{
    ErrorCode,
    config::ProviderConfig,
    providers::{ChatRequest, HttpProvider, Provider, ToolSpec},
    sse::SseDecoder,
    types::{ChatMessage, PermissionCategory, ProviderEvent, ToolCall, ToolResult},
};
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::oneshot,
    task::JoinHandle,
};
use tokio_util::sync::CancellationToken;

struct Captured {
    path: String,
    headers: HashMap<String, String>,
    body: Value,
}

async fn server(
    status: u16,
    body: String,
    delay: Duration,
) -> (String, oneshot::Receiver<Captured>, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("address");
    let (tx, rx) = oneshot::channel();
    let handle = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.expect("accept");
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 4096];
        let boundary = loop {
            let n = stream.read(&mut buffer).await.expect("read");
            assert!(n > 0);
            bytes.extend_from_slice(&buffer[..n]);
            if let Some(pos) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
            assert!(bytes.len() < 65536);
        };
        let head = String::from_utf8_lossy(&bytes[..boundary]);
        let path = head
            .lines()
            .next()
            .expect("request line")
            .split_whitespace()
            .nth(1)
            .expect("path")
            .into();
        let headers: HashMap<String, String> = head
            .lines()
            .skip(1)
            .filter_map(|l| {
                l.split_once(':')
                    .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().into()))
            })
            .collect();
        let length = headers
            .get("content-length")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        while bytes.len() < boundary + 4 + length {
            let n = stream.read(&mut buffer).await.expect("read body");
            assert!(n > 0);
            bytes.extend_from_slice(&buffer[..n]);
        }
        let body_value = serde_json::from_slice(&bytes[boundary + 4..boundary + 4 + length])
            .unwrap_or(Value::Null);
        let _ = tx.send(Captured {
            path,
            headers,
            body: body_value,
        });
        stream.write_all(format!("HTTP/1.1 {status} test\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).as_bytes()).await.expect("headers");
        tokio::time::sleep(delay).await;
        // Arbitrary byte boundaries include multibyte characters and JSON/tool arguments.
        for chunk in body.as_bytes().chunks(7) {
            if stream.write_all(chunk).await.is_err() {
                return;
            }
            tokio::task::yield_now().await;
        }
        let _ = stream.shutdown().await;
    });
    (format!("http://{addr}/v1"), rx, handle)
}

fn request() -> ChatRequest {
    ChatRequest {
        model: "test-model".into(),
        system: "Coded system".into(),
        messages: vec![ChatMessage::User {
            content: "Hello".into(),
        }],
        tools: vec![],
        temperature: Some(0.5),
        max_tokens: Some(100),
        cancel: CancellationToken::new(),
    }
}
fn config(protocol: &str, url: String) -> ProviderConfig {
    ProviderConfig {
        protocol: Some(protocol.into()),
        base_url: Some(url),
        api_key: Some("fixture-secret".into()),
        ..Default::default()
    }
}

#[test]
fn sse_preserves_byte_split_unicode_multiline_and_final_event() {
    let input =
        ": comment\r\nevent: message\r\ndata: İstanbul 😀\r\ndata: second\r\n\r\ndata: tail";
    let mut decoder = SseDecoder::default();
    let mut events = vec![];
    for byte in input.as_bytes() {
        events.extend(decoder.push(&[*byte]).expect("decode"));
    }
    events.extend(decoder.finish());
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].event.as_deref(), Some("message"));
    assert_eq!(events[0].data, "İstanbul 😀\nsecond");
    assert_eq!(events[1].data, "tail");
    assert!(decoder.push(&vec![b'x'; 4 * 1024 * 1024 + 1]).is_err());
}

#[tokio::test]
async fn openai_fragments_calls_usage_reasoning_and_request_contract() {
    let body=[
        json!({"choices":[{"delta":{"content":"Merhaba 😀"}}]}),
        json!({"choices":[{"delta":{"tool_calls":[{"index":0,"id":"call_1","function":{"name":"read_file","arguments":"{\"path\":"}}]}}]}),
        json!({"choices":[{"delta":{"tool_calls":[{"index":0,"function":{"arguments":"\"a.rs\"}"}}]},"finish_reason":"tool_calls"}]}),
        json!({"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":3}}),
    ].iter().map(|v|format!("data: {v}\r\n\r\n")).collect::<String>()+"data: [DONE]\r\n\r\n";
    let (url, rx, handle) = server(200, body, Duration::ZERO).await;
    let provider = HttpProvider::new("openrouter", &config("openai", url)).expect("provider");
    let mut req = request();
    req.model = "gpt-5-mini".into();
    req.tools.push(ToolSpec {
        name: "read_file".into(),
        description: "Read text".into(),
        parameters: json!({"type":"object"}),
        read_only: true,
        category: PermissionCategory::Read,
    });
    let events = provider
        .stream(req)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<coded_core::Result<Vec<_>>>()
        .expect("stream");
    assert!(matches!(&events[0],ProviderEvent::Text{delta} if delta=="Merhaba 😀"));
    assert!(events.iter().any(|e|matches!(e,ProviderEvent::ToolCall{call} if call.id=="call_1" && call.input["path"]=="a.rs")));
    assert!(events.iter().any(|e|matches!(e,ProviderEvent::Usage{usage} if usage.input_tokens==Some(12) && usage.output_tokens==Some(3))));
    let captured = rx.await.expect("captured");
    assert_eq!(captured.path, "/v1/chat/completions");
    assert_eq!(captured.headers["authorization"], "Bearer fixture-secret");
    assert_eq!(captured.body["max_completion_tokens"], 100);
    assert!(captured.body.get("temperature").is_none());
    assert_eq!(captured.body["stream_options"]["include_usage"], true);
    assert_eq!(captured.body["tools"][0]["function"]["name"], "read_file");
    handle.await.expect("server");
}

#[tokio::test]
async fn openai_estimates_missing_usage_and_preserves_malformed_tool_arguments() {
    let body = format!(
        "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
        json!({"choices":[{"delta":{"content":"abcd"}}]}),
        json!({"choices":[{"delta":{"tool_calls":[{"function":{"name":"x","arguments":"broken"}}]}}]})
    );
    let (url, _rx, handle) = server(200, body, Duration::ZERO).await;
    let provider = HttpProvider::new("local", &config("openai", url)).expect("provider");
    let events = provider
        .stream(request())
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<coded_core::Result<Vec<_>>>()
        .expect("stream");
    assert!(events.iter().any(
        |e| matches!(e,ProviderEvent::ToolCall{call} if call.input["__parse_error"]=="broken")
    ));
    assert!(
        events
            .iter()
            .any(|e| matches!(e,ProviderEvent::Usage{usage} if usage.output_tokens==Some(1)))
    );
    handle.await.expect("server");
}

#[tokio::test]
async fn anthropic_blocks_and_tool_result_pairing() {
    let body=[json!({"type":"message_start","message":{"usage":{"input_tokens":9}}}),json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hi"}}),json!({"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"t1","name":"read_file"}}),json!({"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"path\":\"x\"}"}}),json!({"type":"content_block_stop","index":1}),json!({"type":"message_delta","delta":{"stop_reason":"tool_use"},"usage":{"output_tokens":2}})].iter().map(|v|format!("data: {v}\n\n")).collect();
    let (url, rx, handle) = server(200, body, Duration::ZERO).await;
    let provider = HttpProvider::new("anthropic", &config("anthropic", url)).expect("provider");
    let mut req = request();
    req.messages.push(ChatMessage::Assistant {
        content: "".into(),
        tool_calls: Some(vec![ToolCall {
            id: "prior".into(),
            name: "read_file".into(),
            input: Default::default(),
        }]),
    });
    req.messages.push(ChatMessage::Tool {
        result: ToolResult {
            tool_call_id: "prior".into(),
            name: "read_file".into(),
            content: "data".into(),
            is_error: Some(true),
            metadata: None,
        },
    });
    let events = provider
        .stream(req)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<coded_core::Result<Vec<_>>>()
        .expect("stream");
    assert!(events.iter().any(
        |e| matches!(e,ProviderEvent::ToolCall{call} if call.id=="t1" && call.input["path"]=="x")
    ));
    let captured = rx.await.expect("captured");
    assert_eq!(captured.headers["x-api-key"], "fixture-secret");
    assert_eq!(captured.headers["anthropic-version"], "2023-06-01");
    assert_eq!(
        captured.body["messages"][2]["content"][0]["type"],
        "tool_result"
    );
    assert_eq!(captured.body["messages"][2]["content"][0]["is_error"], true);
    handle.await.expect("server");
}

#[tokio::test]
async fn google_calls_usage_and_schema_filtering() {
    let body = format!(
        "data: {}\n\n",
        json!({"candidates":[{"content":{"parts":[{"text":"Hi"},{"functionCall":{"name":"read_file","args":{"path":"x"}}}]},"finishReason":"STOP"}],"usageMetadata":{"promptTokenCount":8,"candidatesTokenCount":2}})
    );
    let (url, rx, handle) = server(200, body, Duration::ZERO).await;
    let provider = HttpProvider::new("google", &config("google", url)).expect("provider");
    let mut req = request();
    req.model = "models/test".into();
    req.tools.push(ToolSpec{name:"read_file".into(),description:"Read".into(),parameters:json!({"type":"object","additionalProperties":false,"properties":{"path":{"type":"string","default":"x"}}}),read_only:true,category:PermissionCategory::Read});
    let events = provider
        .stream(req)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<coded_core::Result<Vec<_>>>()
        .expect("stream");
    assert!(
        events
            .iter()
            .any(|e| matches!(e,ProviderEvent::ToolCall{call} if call.name=="read_file"))
    );
    let captured = rx.await.expect("captured");
    assert!(
        captured
            .path
            .contains("models%2Ftest:streamGenerateContent?alt=sse")
    );
    assert_eq!(captured.headers["x-goog-api-key"], "fixture-secret");
    let schema = &captured.body["tools"][0]["functionDeclarations"][0]["parameters"];
    assert!(schema.get("additionalProperties").is_none());
    assert!(schema["properties"]["path"].get("default").is_none());
    handle.await.expect("server");
}

#[tokio::test]
async fn http_error_classification_and_secret_redaction() {
    for (status, code) in [
        (401, ErrorCode::Auth),
        (403, ErrorCode::Auth),
        (429, ErrorCode::RateLimit),
        (503, ErrorCode::Provider),
        (400, ErrorCode::Provider),
    ] {
        let (url, _rx, handle) = server(
            status,
            json!({"error":{"message":"bad fixture-secret"}}).to_string(),
            Duration::ZERO,
        )
        .await;
        let provider = HttpProvider::new("local", &config("openai", url)).expect("provider");
        let events = provider.stream(request()).collect::<Vec<_>>().await;
        let error = events.into_iter().find_map(Result::err).expect("error");
        assert_eq!(error.code, code);
        assert!(!error.message.contains("fixture-secret"));
        assert!(error.message.contains("[redacted]"));
        handle.await.expect("server");
    }
}

#[tokio::test]
async fn cancellation_interrupts_a_stalled_stream() {
    let (url, rx, handle) = server(200, "data: {}\n\n".into(), Duration::from_secs(60)).await;
    let provider = HttpProvider::new("local", &config("openai", url)).expect("provider");
    let req = request();
    let cancel = req.cancel.clone();
    let operation = provider.stream(req).collect::<Vec<_>>();
    tokio::pin!(operation);
    tokio::select! {_= &mut operation=>panic!("unexpected finish"),_=tokio::time::sleep(Duration::from_millis(50))=>{}}
    rx.await.expect("request accepted");
    cancel.cancel();
    let events = tokio::time::timeout(Duration::from_secs(1), operation)
        .await
        .expect("cancel latency");
    assert!(
        events
            .iter()
            .any(|e| matches!(e,Err(error) if error.code==ErrorCode::Aborted))
    );
    handle.abort();
    let _ = handle.await;
}
