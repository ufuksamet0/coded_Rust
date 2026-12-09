#![allow(clippy::expect_used)]
use coded_core::{prompt, types::ModeDefinition};
use serde_json::Value;
use std::{fs, path::Path};
use tokio_util::sync::CancellationToken;
fn normalize(mut text: String, workspace: &Path) -> String {
    text = text.replace(workspace.to_string_lossy().as_ref(), "<WORKSPACE>");
    for (prefix, marker) in [
        ("- Platform:", "<PLATFORM>"),
        ("- Shell:", "<SHELL>"),
        ("- Date:", "<DATE>"),
        ("- Git:", "<GIT>"),
    ] {
        if let Some(start) = text.find(&format!("\n{prefix}")) {
            let start = start + 1;
            let end = text[start..].find('\n').map_or(text.len(), |i| start + i);
            text.replace_range(start..end, &format!("{prefix} {marker}"));
        }
    }
    text
}
#[tokio::test]
async fn full_system_prompt_matches_original_project_context_cases() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../../docs/evidence/original-prompt.json"))
            .expect("source fixture");
    let mode: ModeDefinition = serde_json::from_value(fixture["mode"].clone()).expect("mode");
    let mut failures = vec![];
    for case in fixture["cases"].as_array().expect("cases") {
        #[cfg(not(unix))]
        if case.get("links").is_some() {
            continue;
        }
        let dir = tempfile::tempdir().expect("isolated fixture");
        let workspace = dir.path().join("workspace");
        fs::create_dir(&workspace).expect("workspace");
        for name in case["dirs"].as_array().expect("directories") {
            fs::create_dir_all(workspace.join(name.as_str().expect("name"))).expect("directory");
        }
        for (name, data) in case["files"].as_object().expect("files") {
            let path = workspace.join(name);
            fs::create_dir_all(path.parent().expect("parent")).expect("parents");
            let bytes: Vec<u8> = serde_json::from_value(data.clone()).expect("file bytes");
            fs::write(path, bytes).expect("file");
        }
        if let Some(outside) = case["outside"].as_str() {
            fs::write(dir.path().join("outside.md"), outside).expect("test-owned sibling");
        }
        #[cfg(unix)]
        if let Some(links) = case["links"].as_array() {
            for link in links {
                std::os::unix::fs::symlink(
                    link[1].as_str().expect("target"),
                    workspace.join(link[0].as_str().expect("link")),
                )
                .expect("link");
            }
        }
        let actual = prompt::build_system_prompt(
            &workspace,
            &mode,
            "fixture-model",
            "fixture",
            case["extra"].as_str(),
            &CancellationToken::new(),
        )
        .await
        .expect("prompt");
        let platform = match std::env::consts::OS {
            "macos" => "darwin",
            "windows" => "win32",
            other => other,
        };
        let arch = match std::env::consts::ARCH {
            "aarch64" => "arm64",
            "x86_64" => "x64",
            "x86" => "ia32",
            other => other,
        };
        if fixture["host"]["platform"] == platform && fixture["host"]["arch"] == arch {
            assert!(actual.contains(&format!(
                    "- Platform: {platform} {arch} ({})",
                    fixture["host"]["release"]
                        .as_str()
                        .expect("Node native release")
                )));
        }
        let expected = if case["boundary"].as_bool() == Some(true) {
            case["expectedSafe"].as_str()
        } else {
            case["expected"].as_str()
        }
        .expect("expected");
        let actual = normalize(actual, &workspace);
        if actual != expected {
            let line = actual
                .split('\n')
                .zip(expected.split('\n'))
                .position(|(a, b)| a != b)
                .map(|i| i + 1);
            failures.push(format!(
                "{} (first differing line: {line:?})",
                case["name"].as_str().expect("name")
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} prompt cases differ: {}",
        failures.len(),
        failures.join(", ")
    );
}

#[test]
fn project_instruction_lookup_is_independent_of_home_environment() {
    const MARKER: &str = "CODED_TEST_PROMPT_WITHOUT_HOME";
    if std::env::var_os(MARKER).is_none() {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args([
                "--exact",
                "project_instruction_lookup_is_independent_of_home_environment",
                "--nocapture",
            ])
            .env_remove("HOME")
            .env_remove("USERPROFILE")
            .env_remove("HOMEDRIVE")
            .env_remove("HOMEPATH")
            .env(MARKER, "1")
            .output()
            .expect("isolated child");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        return;
    }
    let dir = tempfile::tempdir().expect("temp");
    fs::write(
        dir.path().join("AGENTS.md"),
        "Home-independent project guide",
    )
    .expect("guide");
    let config = coded_core::config::defaults().expect("config");
    let mode = coded_core::modes::get_mode(&config, "build").expect("mode");
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let value = runtime
        .block_on(prompt::build_system_prompt(
            dir.path(),
            &mode,
            "fixture",
            "fixture",
            None,
            &CancellationToken::new(),
        ))
        .expect("prompt");
    assert!(value.contains("## AGENTS.md\nHome-independent project guide"));
}
