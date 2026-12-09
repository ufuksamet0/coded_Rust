#![allow(clippy::expect_used)]
#[cfg(unix)]
use coded_core::shell;
use coded_core::{
    config,
    tools::{ToolRegistry, apply_edit},
};
use serde_json::json;
#[cfg(unix)]
use std::time::Duration;
use std::{fs, path::Path};
use tokio_util::sync::CancellationToken;

fn registry() -> ToolRegistry {
    ToolRegistry::new(&config::defaults().expect("config")).expect("registry")
}
async fn run(
    name: &str,
    input: serde_json::Value,
    root: &Path,
) -> coded_core::Result<coded_core::tools::ToolOutput> {
    registry()
        .run(
            name,
            input.as_object().expect("object").clone(),
            root.into(),
            CancellationToken::new(),
        )
        .await
}

#[tokio::test]
async fn read_write_edit_preview_and_metadata() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path();
    let created = run(
        "write_file",
        json!({"path":"src/test.txt","content":"hello\nworld\n"}),
        root,
    )
    .await
    .expect("write");
    assert_eq!(created.content, "Created src/test.txt (+2 −0, 3 lines).");
    assert_eq!(created.metadata["created"], true);
    let read = run(
        "read_file",
        json!({"path":"src/test.txt","offset":"2","limit":1}),
        root,
    )
    .await
    .expect("read");
    assert_eq!(
        read.content,
        "2\tworld\n\n… 1 more lines. Read again with offset=3."
    );
    assert_eq!(read.metadata["totalLines"], 3);
    let input = json!({"path":"src/test.txt","old_string":"world","new_string":"Rust"});
    let preview = registry()
        .preview("edit_file", input.as_object().expect("object"), root)
        .await
        .expect("preview");
    assert!(preview.diff.expect("diff").contains("+Rust"));
    let edited = run("edit_file", input, root).await.expect("edit");
    assert_eq!(edited.content, "Updated src/test.txt (+1 −1).");
    assert_eq!(
        fs::read_to_string(root.join("src/test.txt")).expect("read"),
        "hello\nRust\n"
    );
}

#[test]
fn edits_are_exact_unique_and_nonoverlapping() {
    assert!(apply_edit("abc", "", "x", false).is_err());
    assert!(apply_edit("abc", "z", "x", false).is_err());
    assert!(apply_edit("a a", "a", "b", false).is_err());
    assert_eq!(apply_edit("a a", "a", "b", true).expect("replace"), "b b");
    assert_eq!(
        apply_edit("aaa", "aa", "b", false).expect("nonoverlap"),
        "ba"
    );
}

#[tokio::test]
async fn read_failure_paths_and_limits() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path();
    assert_eq!(
        run("read_file", json!({"path":"missing"}), root)
            .await
            .expect("missing")
            .is_error,
        Some(true)
    );
    assert!(
        run("read_file", json!({"path":"."}), root)
            .await
            .expect("directory")
            .content
            .contains("directory")
    );
    fs::write(root.join("binary"), [0, 1, 2]).expect("write");
    assert!(
        run("read_file", json!({"path":"binary"}), root)
            .await
            .is_err()
    );
    fs::write(root.join("large"), vec![b'a'; 2_000_001]).expect("write");
    assert_eq!(
        run("read_file", json!({"path":"large"}), root)
            .await
            .expect("limit")
            .is_error,
        Some(true)
    );
    assert!(
        run(
            "write_file",
            json!({"path":"../escape","content":"bad"}),
            root
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn directory_glob_and_search_contracts() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path();
    fs::create_dir_all(root.join("src")).expect("mkdir");
    fs::create_dir_all(root.join("node_modules/pkg")).expect("mkdir");
    fs::write(root.join("src/a.txt"), "hello hello\nWORLD\n").expect("write");
    fs::write(root.join("z.txt"), "other\n").expect("write");
    fs::write(root.join("node_modules/pkg/hidden.txt"), "hello\n").expect("write");
    let list = run("list_dir", json!({}), root).await.expect("list");
    assert!(list.content.contains("src/\n  a.txt"));
    assert!(!list.content.contains("node_modules"));
    let glob = run("glob", json!({"pattern":"**/*.txt"}), root)
        .await
        .expect("glob");
    assert_eq!(glob.content, "src/a.txt\nz.txt");
    assert_eq!(glob.metadata["count"], 2);
    let grep = run("grep", json!({"pattern":"world","path":"src"}), root)
        .await
        .expect("grep");
    assert!(grep.content.contains("a.txt:2:"));
    let fallback = run("grep", json!({"pattern":r"(hello) \1","path":"src"}), root)
        .await
        .expect("fallback");
    assert!(fallback.content.contains("a.txt:1:"));
    assert_eq!(
        run("grep", json!({"pattern":"["}), root)
            .await
            .expect("invalid")
            .is_error,
        Some(true)
    );
}

#[tokio::test]
async fn command_preview_warns_and_reports_cwd() {
    let dir = tempfile::tempdir().expect("temp");
    fs::create_dir(dir.path().join("sub")).expect("mkdir");
    let input = json!({"command":"sudo echo inspect","cwd":"sub"});
    let preview = registry()
        .preview(
            "run_command",
            input.as_object().expect("object"),
            dir.path(),
        )
        .await
        .expect("preview");
    assert!(
        preview
            .warning
            .expect("warning")
            .contains("elevated privileges")
    );
    assert_eq!(preview.reason.as_deref(), Some("in sub"));
}

#[cfg(unix)]
#[tokio::test]
async fn shell_captures_errors_and_limits_output_without_deadlock() {
    let dir = tempfile::tempdir().expect("temp");
    let cancel = CancellationToken::new();
    let result = shell::run_shell(
        "printf coded-ok; printf warning >&2; exit 7",
        dir.path(),
        2000,
        &cancel,
    )
    .await
    .expect("shell");
    assert_eq!(result.code, Some(7));
    assert_eq!(result.stdout, "coded-ok");
    assert_eq!(result.stderr, "warning");
    let result = shell::run_shell("yes x | head -c 350000", dir.path(), 3000, &cancel)
        .await
        .expect("bounded");
    assert_eq!(result.stdout.len(), 300_000);
    assert_eq!(result.code, Some(0));
}

#[cfg(unix)]
#[tokio::test]
async fn shell_timeout_and_cancellation_stop_process_groups() {
    let dir = tempfile::tempdir().expect("temp");
    let cancel = CancellationToken::new();
    let timed = shell::run_shell("sleep 20 & wait", dir.path(), 100, &cancel)
        .await
        .expect("timeout");
    assert!(timed.timed_out);
    assert!(timed.duration_ms < 3000);
    let cancel = CancellationToken::new();
    let operation = shell::run_shell("sleep 20 & wait", dir.path(), 20_000, &cancel);
    tokio::pin!(operation);
    tokio::select! {result=&mut operation=>panic!("unexpected finish {result:?}"),_=tokio::time::sleep(Duration::from_millis(50))=>{}}
    cancel.cancel();
    let stopped = tokio::time::timeout(Duration::from_secs(3), operation)
        .await
        .expect("deadline")
        .expect("cancel");
    assert!(stopped.aborted);
}

#[tokio::test]
async fn file_tools_require_an_existing_workspace_directory() {
    let dir = tempfile::tempdir().expect("isolated test directory");
    let missing = dir.path().join("missing-workspace");
    let bad = run(
        "write_file",
        json!({"path":"note.txt","content":"sample"}),
        &missing,
    )
    .await
    .expect_err("missing root is rejected");
    assert_eq!(bad.code, coded_core::ErrorCode::Permission);
    assert!(!missing.exists());
    let file = dir.path().join("not-a-directory");
    fs::write(&file, "sample").expect("fixture");
    let bad = run("list_dir", json!({}), &file)
        .await
        .expect_err("file root is rejected");
    assert_eq!(bad.code, coded_core::ErrorCode::Permission);
}

#[tokio::test]
async fn scoped_replacement_publishes_complete_contents_and_removes_temporary_file() {
    let root = tempfile::tempdir().expect("isolated workspace");
    let parent = root.path().join("nested");
    fs::create_dir(&parent).expect("parent");
    let existing = parent.join("sample.txt");
    fs::write(&existing, "first revision").expect("seed");
    let new = "second revision\n".repeat(1000);
    run(
        "write_file",
        json!({"path":"nested/sample.txt","content":new}),
        root.path(),
    )
    .await
    .expect("scoped atomic replacement");
    assert_eq!(
        fs::read_to_string(&existing).expect("complete revision"),
        new
    );
    assert_eq!(fs::read_dir(parent).expect("directory").count(), 1);
}
