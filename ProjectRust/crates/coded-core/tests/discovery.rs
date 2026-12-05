#![allow(clippy::expect_used)]
use coded_core::{
    ErrorCode, catalog,
    config::{self, CodedConfig, ProviderConfig},
    discovery::ModelDiscovery,
    model_client::ModelClient,
};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::mpsc,
    task::JoinHandle,
};
use tokio_util::sync::CancellationToken;

struct Reply {
    status: u16,
    body: String,
    stall: bool,
}
impl Reply {
    fn json(value: Value) -> Self {
        Self {
            status: 200,
            body: value.to_string(),
            stall: false,
        }
    }
}
struct Server {
    url: String,
    count: Arc<AtomicUsize>,
    requests: mpsc::UnboundedReceiver<String>,
    task: JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn server(replies: Vec<Reply>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}/v1", listener.local_addr().expect("address"));
    let count = Arc::new(AtomicUsize::new(0));
    let counter = count.clone();
    let (tx, requests) = mpsc::unbounded_channel();
    let task = tokio::spawn(async move {
        for reply in replies {
            let (mut stream, _) = listener.accept().await.expect("accept");
            let mut bytes = vec![];
            let mut chunk = [0u8; 4096];
            loop {
                let n = stream.read(&mut chunk).await.expect("read");
                assert!(n > 0);
                bytes.extend_from_slice(&chunk[..n]);
                assert!(bytes.len() < 65536);
                if bytes.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            counter.fetch_add(1, Ordering::SeqCst);
            let _ = tx.send(String::from_utf8(bytes).expect("headers"));
            if reply.stall {
                let _=stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 1000\r\nConnection: close\r\n\r\n").await;
                std::future::pending::<()>().await;
            } else {
                let _=stream.write_all(format!("HTTP/1.1 {} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",reply.status,reply.body.len(),reply.body).as_bytes()).await;
            }
        }
    });
    Server {
        url,
        count,
        requests,
        task,
    }
}
fn provider(url: &str, key: &str) -> ProviderConfig {
    ProviderConfig {
        base_url: Some(url.into()),
        api_key: Some(key.into()),
        enabled: Some(true),
        protocol: Some("openai".into()),
        ..Default::default()
    }
}
fn config(url: &str) -> CodedConfig {
    let mut cfg = config::defaults().expect("defaults");
    for p in cfg.providers.values_mut() {
        p.api_key = None;
        p.enabled = Some(false);
    }
    cfg.providers
        .insert("openrouter".into(), provider(url, "fixture-key"));
    cfg
}
fn catalog_body(id: &str) -> Value {
    json!({"data":[{"id":id,"name":"Fixture model","context_length":32000,"top_provider":null}]})
}
async fn received(server: &mut Server) -> String {
    tokio::time::timeout(Duration::from_secs(2), server.requests.recv())
        .await
        .expect("request timeout")
        .expect("request")
}

#[tokio::test]
async fn metadata_maps_original_nullish_precedence_and_recommendation_rules() {
    let oracle: Value =
        serde_json::from_str(include_str!("original-fixtures.json")).expect("original oracle");
    let rows = oracle["openRouterModels"]
        .as_array()
        .expect("original mappings");
    let api = json!({"data":rows.iter().map(|row|row["input"].clone()).collect::<Vec<_>>()});
    let mut server = server(vec![Reply::json(api)]).await;
    let discovery = ModelDiscovery::new().expect("discovery");
    let models = discovery
        .fetch_openrouter(
            &provider(&format!("{}/", server.url), "fixture-secret"),
            false,
            &CancellationToken::new(),
        )
        .await
        .expect("models");
    let expected = rows
        .iter()
        .map(|row| {
            let mut output = row["output"].clone();
            output["provider"] = json!("openrouter");
            output
        })
        .collect::<Vec<_>>();
    assert_eq!(
        serde_json::to_value(&models).expect("json"),
        json!(expected)
    );
    let headers = received(&mut server).await.to_lowercase();
    assert!(headers.starts_with("get /v1/models http/1.1"));
    assert!(headers.contains("authorization: bearer fixture-secret"));
}
#[tokio::test]
async fn cache_is_reused_forced_cleared_and_scoped_to_auth_and_endpoint() {
    let server = server(vec![
        Reply::json(catalog_body("one")),
        Reply::json(catalog_body("two")),
        Reply::json(catalog_body("auth-b")),
        Reply::json(catalog_body("after-clear")),
    ])
    .await;
    let discovery = ModelDiscovery::new().expect("discovery");
    let a = provider(&server.url, "a");
    let b = provider(&server.url, "b");
    let cancel = CancellationToken::new();
    assert_eq!(
        discovery
            .fetch_openrouter(&a, false, &cancel)
            .await
            .expect("first")[0]
            .model
            .id,
        "one"
    );
    assert_eq!(
        discovery
            .fetch_openrouter(&a, false, &cancel)
            .await
            .expect("cached")[0]
            .model
            .id,
        "one"
    );
    assert_eq!(server.count.load(Ordering::SeqCst), 1);
    assert_eq!(
        discovery
            .fetch_openrouter(&a, true, &cancel)
            .await
            .expect("force")[0]
            .model
            .id,
        "two"
    );
    assert_eq!(
        discovery
            .fetch_openrouter(&b, false, &cancel)
            .await
            .expect("different key")[0]
            .model
            .id,
        "auth-b"
    );
    let other = server_one("other-endpoint").await;
    assert_eq!(
        discovery
            .fetch_openrouter(&provider(&other.url, "a"), false, &cancel)
            .await
            .expect("other")[0]
            .model
            .id,
        "other-endpoint"
    );
    discovery.clear().await;
    assert_eq!(
        discovery
            .fetch_openrouter(&a, false, &cancel)
            .await
            .expect("clear")[0]
            .model
            .id,
        "after-clear"
    );
    assert_eq!(server.count.load(Ordering::SeqCst), 4);
}
async fn server_one(id: &str) -> Server {
    server(vec![Reply::json(catalog_body(id))]).await
}
#[tokio::test]
async fn stale_survives_http_and_parse_errors_but_clear_and_cancel_take_precedence() {
    let mut server = server(vec![
        Reply::json(catalog_body("stale")),
        Reply {
            status: 503,
            body: "fixture-secret".into(),
            stall: false,
        },
        Reply {
            status: 200,
            body: "{bad".into(),
            stall: false,
        },
    ])
    .await;
    let discovery = ModelDiscovery::with_ttl(Duration::ZERO).expect("discovery");
    let provider = provider(&server.url, "fixture-secret");
    let cancel = CancellationToken::new();
    let original = discovery
        .fetch_openrouter(&provider, false, &cancel)
        .await
        .expect("initial");
    assert_eq!(
        discovery
            .fetch_openrouter(&provider, false, &cancel)
            .await
            .expect("http fallback"),
        original
    );
    assert_eq!(
        discovery
            .fetch_openrouter(&provider, false, &cancel)
            .await
            .expect("parse fallback"),
        original
    );
    for _ in 0..3 {
        received(&mut server).await;
    }
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert_eq!(
        discovery
            .fetch_openrouter(&provider, false, &cancelled)
            .await
            .expect_err("cancel stale")
            .code,
        ErrorCode::Aborted
    );
    discovery.clear().await;
    let error = discovery
        .fetch_openrouter(&provider, false, &cancel)
        .await
        .expect_err("closed server after clear");
    assert_eq!(error.code, ErrorCode::Network);
    assert!(!format!("{error:?}").contains("fixture-secret"));
}
#[tokio::test]
async fn pending_network_cancellation_does_not_return_stale_data() {
    let mut server = server(vec![
        Reply::json(catalog_body("stale")),
        Reply {
            status: 200,
            body: String::new(),
            stall: true,
        },
    ])
    .await;
    let discovery = Arc::new(ModelDiscovery::with_ttl(Duration::ZERO).expect("discovery"));
    let provider = provider(&server.url, "key");
    discovery
        .fetch_openrouter(&provider, false, &CancellationToken::new())
        .await
        .expect("initial");
    received(&mut server).await;
    let cancel = CancellationToken::new();
    let token = cancel.clone();
    let owner = discovery.clone();
    let task = tokio::spawn(async move { owner.fetch_openrouter(&provider, false, &token).await });
    received(&mut server).await;
    cancel.cancel();
    let error = tokio::time::timeout(Duration::from_secs(1), task)
        .await
        .expect("cancellation timeout")
        .expect("task")
        .expect_err("cancel");
    assert_eq!(error.code, ErrorCode::Aborted);
}
#[tokio::test]
async fn list_preserves_base_order_and_api_duplicates_and_falls_back_without_network_credentials() {
    let preset = catalog::presets()
        .expect("presets")
        .into_iter()
        .find(|p| p.id == "openrouter")
        .expect("openrouter");
    let existing = &preset.models[0].id;
    let server=server(vec![Reply::json(json!({"data":[{"id":existing,"name":"Ignored override"},{"id":"new/chat","name":"New"},{"id":"new/chat","name":"Duplicate"}]}))]).await;
    let discovery = ModelDiscovery::new().expect("discovery");
    let cfg = config(&server.url);
    let base = catalog::list_models(&cfg.providers, true).expect("base");
    let listed = discovery
        .list(&cfg, true, &CancellationToken::new())
        .await
        .expect("list");
    assert_eq!(&listed[..base.len()], base);
    assert_eq!(listed.len(), base.len() + 2);
    assert_eq!(listed.last().expect("last").model.label, "Duplicate");
    let mut disabled = cfg.clone();
    disabled
        .providers
        .get_mut("openrouter")
        .expect("provider")
        .enabled = Some(false);
    assert!(
        discovery
            .list(&disabled, true, &CancellationToken::new())
            .await
            .expect("disabled")
            .is_empty()
    );
    assert_eq!(server.count.load(Ordering::SeqCst), 1);
    let bad = server_one("unused").await;
    let mut invalid = config(&bad.url);
    invalid
        .providers
        .get_mut("openrouter")
        .expect("provider")
        .api_key = None;
    invalid
        .providers
        .get_mut("openrouter")
        .expect("provider")
        .enabled = Some(false);
    assert!(
        discovery
            .list(&invalid, true, &CancellationToken::new())
            .await
            .expect("not connected")
            .is_empty()
    );
    assert_eq!(bad.count.load(Ordering::SeqCst), 0);
}
async fn worker_result(client: &ModelClient) -> Vec<coded_core::catalog::ModelInfo> {
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if let Some(models) = client.poll().expect("worker") {
                return models;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("worker result timeout")
}
#[tokio::test]
async fn frontend_worker_reuses_cache_and_newest_configuration_wins_over_inflight_work() {
    let server = server_one("cached-worker").await;
    let client = ModelClient::spawn().expect("worker");
    let cfg = config(&server.url);
    client.refresh(cfg.clone(), true).expect("refresh");
    assert!(
        worker_result(&client)
            .await
            .iter()
            .any(|m| m.model.id == "cached-worker")
    );
    client.refresh(cfg, true).expect("cached refresh");
    assert!(
        worker_result(&client)
            .await
            .iter()
            .any(|m| m.model.id == "cached-worker")
    );
    assert_eq!(server.count.load(Ordering::SeqCst), 1);
    let mut slow = super_slow_server().await;
    client
        .refresh(config(&slow.url), true)
        .expect("slow refresh");
    received(&mut slow).await;
    let mut newest = config(&slow.url);
    newest
        .providers
        .get_mut("openrouter")
        .expect("provider")
        .enabled = Some(false);
    for _ in 0..100 {
        client
            .refresh(newest.clone(), true)
            .expect("replace pending");
    }
    assert!(worker_result(&client).await.is_empty());
    assert_eq!(slow.count.load(Ordering::SeqCst), 1);
}
async fn super_slow_server() -> Server {
    server(vec![Reply {
        status: 200,
        body: String::new(),
        stall: true,
    }])
    .await
}

#[tokio::test]
async fn cache_evicts_oldest_entry_at_sixteen_scopes() {
    let first = server(vec![
        Reply::json(catalog_body("first")),
        Reply::json(catalog_body("first-refetched")),
    ])
    .await;
    let discovery = ModelDiscovery::new().expect("discovery");
    let cancel = CancellationToken::new();
    discovery
        .fetch_openrouter(&provider(&first.url, "key"), false, &cancel)
        .await
        .expect("first");
    for n in 0..16 {
        let other = server_one(&format!("other-{n}")).await;
        discovery
            .fetch_openrouter(&provider(&other.url, "key"), false, &cancel)
            .await
            .expect("other");
    }
    let models = discovery
        .fetch_openrouter(&provider(&first.url, "key"), false, &cancel)
        .await
        .expect("refetch after eviction");
    assert_eq!(models[0].model.id, "first-refetched");
    assert_eq!(first.count.load(Ordering::SeqCst), 2);
}
#[tokio::test]
async fn malformed_entries_and_oversized_catalogs_never_populate_cache() {
    let server = server(vec![
        Reply::json(json!({"data":[{"id":12,"name":"invalid"}]})),
        Reply {
            status: 200,
            body: " ".repeat(16 * 1024 * 1024 + 1),
            stall: false,
        },
    ])
    .await;
    let discovery = ModelDiscovery::new().expect("discovery");
    let provider = provider(&server.url, "fixture-secret");
    let cancel = CancellationToken::new();
    let invalid = discovery
        .fetch_openrouter(&provider, false, &cancel)
        .await
        .expect_err("invalid id");
    assert!(invalid.message.contains("invalid model ID"));
    let oversized = discovery
        .fetch_openrouter(&provider, false, &cancel)
        .await
        .expect_err("body bound");
    assert!(oversized.message.contains("safety limit"));
    assert!(!format!("{oversized:?}").contains("fixture-secret"));
    assert_eq!(server.count.load(Ordering::SeqCst), 2);
}
