#![allow(clippy::expect_used)]
use coded_core::{
    client::{Client, ClientEvent, ClientOptions, ClientSnapshot},
    config::{self, ProviderConfig},
    session::SessionStore,
    types::ChatMessage,
};
use std::{
    io::{Read, Write},
    net::TcpListener,
    time::{Duration, Instant},
};

fn next(client: &mut Client) -> ClientEvent {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(event) = client.poll().expect("connected worker") {
            return event;
        }
        assert!(Instant::now() < deadline, "worker event timeout");
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn ready(client: &mut Client) -> ClientSnapshot {
    loop {
        match next(client) {
            ClientEvent::Ready(snapshot) => return snapshot,
            ClientEvent::Failed(error) => panic!("{}", error.message),
            _ => {}
        }
    }
}
fn options(root: &std::path::Path, url: String) -> ClientOptions {
    let mut cfg = config::defaults().expect("defaults");
    cfg.providers.insert(
        "fixture".into(),
        ProviderConfig {
            protocol: Some("openai".into()),
            base_url: Some(url),
            ..Default::default()
        },
    );
    ClientOptions {
        workspace: root.into(),
        config_dir: root.join("home"),
        config: cfg,
        model_ref: "fixture/model".into(),
        mode_id: "build".into(),
        resume: None,
        yolo: false,
    }
}
#[test]
fn startup_snapshot_does_not_finish_active_turn_and_chat_is_saved() {
    let temp = tempfile::tempdir().expect("temp");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    listener.set_nonblocking(true).expect("nonblocking");
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut stream = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "server timeout");
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(e) => panic!("{e}"),
            }
        };
        stream
            .set_nonblocking(false)
            .expect("blocking accepted stream");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        let mut bytes = vec![];
        let mut chunk = [0; 4096];
        loop {
            let n = stream.read(&mut chunk).expect("read");
            assert!(n > 0);
            bytes.extend_from_slice(&chunk[..n]);
            if let Some(end) = bytes.windows(4).position(|b| b == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&bytes[..end]);
                let length = headers
                    .lines()
                    .find_map(|line| {
                        line.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|s| s.trim().parse::<usize>().ok())
                    })
                    .expect("length");
                if bytes.len() >= end + 4 + length {
                    break;
                }
            }
        }
        let body = "data: {\"choices\":[{\"delta\":{\"content\":\"Merhaba\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).expect("respond");
    });
    let mut client =
        Client::spawn(options(temp.path(), format!("http://{address}/v1"))).expect("spawn");
    client
        .run("Test prompt".into())
        .expect("run before startup poll");
    assert!(client.is_running());
    assert!(ready(&mut client).messages.is_empty());
    assert!(client.is_running(), "startup Ready cannot end a later Run");
    assert!(client.run("overlap".into()).is_err());
    let snapshot = ready(&mut client);
    assert!(!client.is_running());
    assert!(
        snapshot
            .messages
            .iter()
            .any(|m| matches!(m,ChatMessage::Assistant{content,..} if content=="Merhaba"))
    );
    let saved = SessionStore::new(temp.path().into(), &temp.path().join("home"))
        .load(&snapshot.session.expect("saved meta").id)
        .expect("load");
    assert_eq!(saved.messages.len(), snapshot.messages.len());
    client.fork().expect("fork");
    let fork = ready(&mut client).session.expect("fork meta");
    assert!(fork.parent_id.is_some());
    client.clear().expect("clear");
    assert!(ready(&mut client).messages.is_empty());
    client.resume(saved).expect("resume");
    assert!(!ready(&mut client).messages.is_empty());
    server.join().expect("server");
}
#[test]
fn configuration_failure_ends_turn_without_leaving_client_busy() {
    let temp = tempfile::tempdir().expect("temp");
    let mut opts = options(temp.path(), "http://127.0.0.1:1/v1".into());
    opts.config
        .providers
        .get_mut("fixture")
        .expect("provider")
        .enabled = Some(false);
    let mut client = Client::spawn(opts).expect("spawn");
    loop {
        if matches!(next(&mut client), ClientEvent::Ready(_)) {
            break;
        }
    }
    client.run("test".into()).expect("queue run");
    assert!(matches!(next(&mut client), ClientEvent::Failed(_)));
    assert!(
        client.is_running(),
        "failure is followed by explicit turn completion"
    );
    assert!(matches!(next(&mut client), ClientEvent::TurnFinished));
    assert!(!client.is_running());
}
