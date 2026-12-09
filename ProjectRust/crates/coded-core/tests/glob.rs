#![allow(clippy::expect_used)]
use coded_core::{config, tools::ToolRegistry};
use serde_json::{Value, json};
use std::fs;
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn glob_matches_executed_original_tool_cases() {
    compare_fixture(cfg!(windows)).await;
}

#[tokio::test]
async fn glob_matches_original_portable_filesystem_subset() {
    compare_fixture(true).await;
}

#[tokio::test]
async fn glob_bounds_untrusted_pattern_resources_and_respects_cancellation() {
    let dir = tempfile::tempdir().expect("isolated workspace");
    let registry = ToolRegistry::new(&config::defaults().expect("config")).expect("registry");
    for pattern in [
        "x".repeat(65_537),
        format!("{}a{}", "@(".repeat(129), ")".repeat(129)),
        "{1..1000}{1..1000}".into(),
    ] {
        let result = registry
            .run(
                "glob",
                json!({"pattern":pattern})
                    .as_object()
                    .expect("input")
                    .clone(),
                dir.path().to_owned(),
                CancellationToken::new(),
            )
            .await
            .expect("bounded tool error");
        assert_eq!(result.is_error, Some(true));
    }
    let cancel = CancellationToken::new();
    cancel.cancel();
    let error = registry
        .run(
            "glob",
            json!({"pattern":"**/*"})
                .as_object()
                .expect("input")
                .clone(),
            dir.path().to_owned(),
            cancel,
        )
        .await
        .expect_err("cancelled");
    assert_eq!(error.code, coded_core::ErrorCode::Aborted);
}

async fn compare_fixture(portable: bool) {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../docs/evidence/original-glob.json"))
            .expect("fixture");
    let dir = tempfile::tempdir().expect("isolated workspace");
    let workspace = dir.path().join("workspace");
    fs::create_dir(&workspace).expect("workspace");
    for file in fixture["files"].as_array().expect("files") {
        if portable
            && fixture["portableExcludedFiles"]
                .as_array()
                .expect("portable exclusions")
                .contains(file)
        {
            continue;
        }
        let path = workspace.join(file.as_str().expect("name"));
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, "fixture\n").expect("file");
    }
    #[cfg(unix)]
    for link in fixture["links"].as_array().expect("links") {
        if portable {
            continue;
        }
        std::os::unix::fs::symlink(
            link[1].as_str().expect("target"),
            workspace.join(link[0].as_str().expect("link")),
        )
        .expect("link");
    }
    let registry = ToolRegistry::new(&config::defaults().expect("config")).expect("registry");
    let mut failures = vec![];
    for case in fixture["cases"].as_array().expect("cases") {
        let mut input = case["input"].as_object().expect("input").clone();
        let workspace_text = workspace.to_string_lossy().replace('\\', "/");
        let source_pattern = input["pattern"].as_str().expect("pattern").to_owned();
        let windows_relative = if cfg!(windows) {
            source_pattern.strip_prefix("<WORKSPACE>/")
        } else {
            None
        };
        if let Some(relative) = windows_relative {
            // Windows accepts the directory separately, not in the pattern.
            // Keep checking the denied rooted input and the portable result.
            let mut rooted_input = input.clone();
            rooted_input.insert(
                "pattern".into(),
                json!(source_pattern.replace("<WORKSPACE>", &workspace_text)),
            );
            let rejected = registry
                .run(
                    "glob",
                    rooted_input,
                    workspace.clone(),
                    CancellationToken::new(),
                )
                .await
                .expect_err("Windows rooted glob pattern must be rejected");
            assert_eq!(rejected.code, coded_core::ErrorCode::Permission);
            input.insert("pattern".into(), json!(relative));
        } else {
            let pattern = source_pattern.replace("<WORKSPACE>", &workspace_text);
            input.insert("pattern".into(), json!(pattern));
        }
        let result = registry
            .run("glob", input, workspace.clone(), CancellationToken::new())
            .await
            .expect("tool");
        let mut actual = json!({"content":result.content.replace(&workspace_text, "<WORKSPACE>")});
        if !result.metadata.is_empty() {
            actual["metadata"] = json!(result.metadata);
        }
        if let Some(error) = result.is_error {
            actual["isError"] = json!(error);
        }
        let expected = if portable {
            case.get("expectedWindowsRust")
                .unwrap_or(&case["expectedWindows"])
        } else {
            case.get("expectedRust").unwrap_or(&case["expected"])
        };
        let mut expected = expected.clone();
        if windows_relative.is_some() {
            let output = expected["content"]
                .as_str()
                .expect("expected content")
                .replace("<WORKSPACE>/", "");
            expected["content"] = json!(output);
        }
        if actual != expected {
            failures.push(json!({"input":case["input"],"actual":actual,"expected":expected}));
        }
    }
    assert!(
        failures.is_empty(),
        "{}",
        serde_json::to_string_pretty(&failures).expect("failures")
    );
}

#[tokio::test]
async fn glob_rejects_parent_and_explicit_symlink_escapes() {
    let dir = tempfile::tempdir().expect("isolated parent");
    let workspace = dir.path().join("workspace");
    let outside = dir.path().join("outside");
    fs::create_dir(&workspace).expect("workspace");
    fs::create_dir(&outside).expect("outside");
    fs::write(outside.join("secret.txt"), "test-owned sibling").expect("sibling file");
    let registry = ToolRegistry::new(&config::defaults().expect("config")).expect("registry");
    let patterns = vec![
        "../outside/*.txt".to_owned(),
        format!("{}/*.txt", outside.to_string_lossy()),
    ];
    #[cfg(unix)]
    let patterns = {
        let mut patterns = patterns;
        std::os::unix::fs::symlink(&outside, workspace.join("linked-outside"))
            .expect("outside link");
        patterns.push("linked-outside/*.txt".into());
        patterns
    };
    for pattern in patterns {
        let result = registry
            .run(
                "glob",
                json!({"pattern":pattern})
                    .as_object()
                    .expect("input")
                    .clone(),
                workspace.clone(),
                CancellationToken::new(),
            )
            .await;
        assert_eq!(
            result.expect_err("escape must fail").code,
            coded_core::ErrorCode::Permission
        );
    }
    assert_eq!(
        fs::read_to_string(outside.join("secret.txt")).expect("sibling preserved"),
        "test-owned sibling"
    );
}
