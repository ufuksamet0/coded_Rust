#![allow(clippy::expect_used)]
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};
fn cmd(root: &Path) -> Command {
    std::fs::create_dir_all(root.join("work")).expect("work");
    std::fs::create_dir_all(root.join("home")).expect("home");
    let mut command = Command::new(env!("CARGO_BIN_EXE_coded"));
    command
        .env_clear()
        .env("HOME", root)
        .env("CODED_HOME", root.join("home"))
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("NO_COLOR", "1")
        .env("NO_PROXY", "127.0.0.1")
        .current_dir(root.join("work"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Keep the Windows system directory available to native libraries.
    #[cfg(windows)]
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", system_root);
    }
    command
}
fn run(root: &Path, args: &[&str], input: Option<&str>) -> Output {
    let mut command = cmd(root);
    command.args(args);
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().expect("spawn coded");
    if let Some(input) = input {
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(input.as_bytes())
            .expect("write input");
    }
    child.wait_with_output().expect("wait")
}
fn config(root: &Path, url: &str) {
    std::fs::create_dir_all(root.join("home")).expect("home");
    std::fs::write(root.join("home/config.json"),json!({"model":"fixture/test","providers":{"fixture":{"type":"openai","baseURL":url,"enabled":true,"models":["test"]}}}).to_string()).expect("config");
}
fn server(
    status: u16,
    body: &'static str,
    stalled: bool,
) -> (String, mpsc::Receiver<Value>, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("address");
    listener.set_nonblocking(true).expect("nonblocking");
    let (tx, rx) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut stream = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "request timeout");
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
        let mut buffer = [0u8; 4096];
        let request = loop {
            let n = stream.read(&mut buffer).expect("read");
            assert!(n > 0);
            bytes.extend_from_slice(&buffer[..n]);
            if let Some(end) = bytes.windows(4).position(|s| s == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&bytes[..end]);
                let length = headers
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|s| s.trim().parse::<usize>().ok())
                    })
                    .expect("length");
                if bytes.len() >= end + 4 + length {
                    break serde_json::from_slice(&bytes[end + 4..end + 4 + length]).expect("json");
                }
            }
        };
        let _ = tx.send(request);
        if stalled {
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n"
            );
            // A client may half-close its HTTP request write side. Keep the
            // response pending independently of that normal TCP behavior.
            std::thread::sleep(Duration::from_secs(2));
            return;
        }
        let _ = write!(
            stream,
            "HTTP/1.1 {status} Test\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
    });
    (format!("http://{addr}/v1"), rx, handle)
}
const RESPONSE: &str = "data: {\"choices\":[{\"delta\":{\"content\":\"Merhaba 😀\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":3}}\n\ndata: [DONE]\n\n";
#[test]
fn help_version_and_errors_are_real_binary_contracts() {
    let root = tempfile::tempdir().expect("temp");
    let help = run(root.path(), &["--help"], None);
    assert!(help.status.success());
    assert_eq!(String::from_utf8_lossy(&help.stdout), coded_cli::args::HELP);
    assert!(help.stderr.is_empty());
    let version = run(root.path(), &["--version"], None);
    assert_eq!(version.stdout, b"0.1.0\n");
    let bad = run(root.path(), &["--missing"], None);
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&bad.stderr).starts_with("error: Unknown option: --missing\n\n")
    );
    let no_terminal = run(root.path(), &[], None);
    assert_eq!(no_terminal.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&no_terminal.stderr).contains("Not a terminal"));
}
#[test]
fn init_is_repeatable_and_does_not_overwrite_user_config() {
    let root = tempfile::tempdir().expect("temp");
    let first = run(root.path(), &["init"], None);
    assert!(first.status.success());
    let path = root.path().join("work/.coded/config.json");
    let data: Value = serde_json::from_slice(&std::fs::read(&path).expect("read")).expect("json");
    assert_eq!(data["limits"]["maxSteps"], 40);
    let custom = b"{\"permissions\":{\"deny\":[\"shell\"]}}\n";
    std::fs::write(&path, custom).expect("custom");
    assert!(run(root.path(), &["init"], None).status.success());
    assert_eq!(std::fs::read(path).expect("read"), custom);
}
#[test]
fn models_and_doctor_report_actual_configuration() {
    let root = tempfile::tempdir().expect("temp");
    let empty = run(root.path(), &["models"], None);
    assert!(empty.status.success());
    assert!(String::from_utf8_lossy(&empty.stdout).contains("Bağlı sağlayıcı yok."));
    assert_eq!(run(root.path(), &["doctor"], None).status.code(), Some(1));
    config(root.path(), "http://127.0.0.1:1/v1");
    let models = run(root.path(), &["models"], None);
    assert!(models.status.success());
    assert!(String::from_utf8_lossy(&models.stdout).contains("test"));
    let doctor = run(root.path(), &["doctor"], None);
    assert!(
        doctor.status.success(),
        "{}",
        String::from_utf8_lossy(&doctor.stderr)
    );
    assert!(String::from_utf8_lossy(&doctor.stdout).contains("Rust native runtime"));
    assert!(!doctor.stdout.contains(&0x1b));
}
#[test]
fn piped_ndjson_preserves_prompt_usage_and_stdout_framing() {
    let root = tempfile::tempdir().expect("temp");
    let (url, request, server) = server(200, RESPONSE, false);
    config(root.path(), &url);
    let output = run(
        root.path(),
        &["--json", "-p", "review"],
        Some("  supplied text\n "),
    );
    assert!(
        output.status.success(),
        "status={} stdout={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let request = request
        .recv_timeout(Duration::from_secs(2))
        .expect("request");
    assert_eq!(
        request["messages"]
            .as_array()
            .expect("messages")
            .last()
            .expect("last")["content"],
        "review\n\nsupplied text"
    );
    let events = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).expect("one JSON object per line"))
        .collect::<Vec<_>>();
    assert_eq!(events.first().expect("first")["type"], "turn_start");
    let done = events.last().expect("done");
    assert_eq!(
        *done,
        json!({"type":"done","interrupted":false,"usage":{"inputTokens":5,"outputTokens":3},"messages":2})
    );
    assert!(
        events
            .iter()
            .any(|e| e["type"] == "text" && e["delta"] == "Merhaba 😀")
    );
    server.join().expect("server");
}
#[test]
fn print_text_and_missing_json_prompt_have_expected_streams() {
    let root = tempfile::tempdir().expect("temp");
    let (url, _, server) = server(200, RESPONSE, false);
    config(root.path(), &url);
    let output = run(root.path(), &["-p", "hello"], None);
    assert!(
        output.status.success(),
        "status={} stdout={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Merhaba 😀\n");
    assert!(output.stderr.is_empty());
    server.join().expect("server");
    let missing = run(root.path(), &["--json"], None);
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("No prompt given."));
}
#[cfg(unix)]
#[test]
fn termination_cancels_real_stalled_http_and_emits_done_130() {
    let root = tempfile::tempdir().expect("temp");
    let (url, request, server) = server(200, "", true);
    config(root.path(), &url);
    let mut child = cmd(root.path())
        .args(["--json", "-p", "wait"])
        .spawn()
        .expect("spawn");
    request
        .recv_timeout(Duration::from_secs(5))
        .expect("live HTTP request");
    assert!(
        Command::new("/bin/kill")
            .args(["-TERM", &child.id().to_string()])
            .status()
            .expect("signal")
            .success()
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait().expect("poll").is_some() {
            break;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("cancelled CLI failed to exit");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().expect("output");
    assert_eq!(
        output.status.code(),
        Some(130),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let last: String = String::from_utf8_lossy(&output.stdout)
        .lines()
        .last()
        .expect("last")
        .into();
    let done: Value = serde_json::from_str(&last).expect("done");
    assert_eq!(done["type"], "done");
    assert_eq!(done["interrupted"], true);
    server.join().expect("server");
}
