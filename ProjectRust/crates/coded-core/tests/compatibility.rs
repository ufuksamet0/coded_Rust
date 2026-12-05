#![allow(clippy::expect_used)]
use coded_core::{
    catalog,
    config::{self, ConfigEnvironment, ProviderConfig},
    paths,
    session::{SaveSession, SessionStore},
    types::{ChatMessage, Usage},
};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn oracle() -> Value {
    serde_json::from_str(include_str!("original-fixtures.json")).expect("valid original fixture")
}

#[test]
fn global_settings_ignore_launch_project_but_keep_explicit_and_environment_layers() {
    let root = tempfile::tempdir().expect("temp");
    let home = root.path().join("home");
    let workspace = root.path().join("work");
    fs::create_dir_all(home.join(".coded")).expect("home");
    fs::create_dir_all(workspace.join(".coded")).expect("project");
    let global = home.join(".coded/config.json");
    fs::write(
        &global,
        json!({"model":"global/model","custom":{"keep":true}}).to_string(),
    )
    .expect("global");
    let project = workspace.join(".coded/config.json");
    fs::write(&project, "invalid project JSON").expect("project");
    let mut env = ConfigEnvironment::isolated(home, workspace.clone());
    let cfg = config::load_global(&env).expect("global ignores project");
    assert_eq!(cfg.model, "global/model");
    assert_eq!(cfg.sources, vec![global.clone()]);
    assert!(config::load(&workspace, &env, None, false).is_err());
    config::save_theme(&env, config::Theme::Light).expect("save theme");
    assert_eq!(
        config::load_global(&env).expect("reload").ui.theme,
        config::Theme::Light
    );
    let raw: Value = serde_json::from_slice(&fs::read(&global).expect("read")).expect("json");
    assert_eq!(raw["custom"]["keep"], true);
    assert_eq!(
        fs::read_to_string(&project).expect("project unchanged"),
        "invalid project JSON"
    );
    let explicit = root.path().join("explicit.json");
    fs::write(&explicit, json!({"model":"explicit/model"}).to_string()).expect("explicit");
    env.set("CODED_CONFIG", explicit.to_string_lossy());
    assert_eq!(
        config::load_global(&env).expect("explicit layer").model,
        "explicit/model"
    );
    env.set("CODED_MODEL", "environment/model");
    env.set("CODED_THEME", "dark");
    let cfg = config::load_global(&env).expect("environment layer");
    assert_eq!(cfg.model, "environment/model");
    assert_eq!(cfg.ui.theme, config::Theme::Dark);
    fs::write(&global, "invalid global JSON").expect("corrupt global");
    assert!(config::load_global(&env).is_err());
}

#[test]
fn project_hash_and_model_reference_match_original() {
    let data = oracle();
    let key_fixture = if cfg!(windows) {
        "projectKeysWindows"
    } else {
        "projectKeys"
    };
    for row in data[key_fixture].as_array().expect("keys") {
        assert_eq!(
            paths::project_key(row["input"].as_str().expect("input")),
            row["output"].as_str().expect("output")
        );
    }
    for row in data["modelRefs"].as_array().expect("refs") {
        let (provider, model) = catalog::parse_model_ref(row["input"].as_str().expect("input"));
        assert_eq!(json!({"provider":provider,"model":model}), row["output"]);
    }
}

#[test]
fn title_and_entire_catalog_match_original() {
    let data = oracle();
    for row in data["titles"].as_array().expect("titles") {
        assert_eq!(
            coded_core::session::session_title(row["input"].as_str().expect("input")),
            row["output"].as_str().expect("output")
        );
    }
    let cfg = config::defaults().expect("defaults");
    assert_eq!(
        serde_json::to_value(catalog::list_models(&cfg.providers, false).expect("models"))
            .expect("json"),
        data["models"]
    );
    assert_eq!(
        json!(cfg.providers.keys().collect::<Vec<_>>()),
        data["providerIds"]
    );
}

#[test]
fn config_precedence_and_secret_resolution() {
    let root = tempfile::tempdir().expect("temp");
    let home = root.path().join("home");
    let ws = root.path().join("work");
    fs::create_dir_all(home.join(".coded")).expect("mkdir");
    fs::create_dir_all(ws.join(".coded")).expect("mkdir");
    fs::write(home.join(".coded/config.json"),json!({"model":"global/model","limits":{"maxSteps":2},"providers":{"custom":{"type":"meta","apiKey":"env:TEST_KEY","baseURL":"env:TEST_URL"}},"permissions":{"allow":["read"]}}).to_string()).expect("write");
    fs::write(ws.join(".coded/config.json"),json!({"model":"workspace/model","limits":{"maxSteps":3},"permissions":{"allow":["shell"]}}).to_string()).expect("write");
    let explicit = root.path().join("explicit.json");
    fs::write(
        &explicit,
        json!({"model":"explicit/model","limits":{"contextTokens":99}}).to_string(),
    )
    .expect("write");
    let mut env = ConfigEnvironment::isolated(home, root.path().into());
    env.set("CODED_CONFIG", explicit.to_string_lossy());
    env.set("TEST_KEY", "fixture-key");
    env.set("TEST_URL", "http://localhost:1234");
    env.set("CODED_MODEL", "env/model");
    env.set("CODED_THEME", "light");
    let cfg = config::load(
        &ws,
        &env,
        Some(&json!({"model":"override/model","limits":{"maxSteps":4}})),
        false,
    )
    .expect("load");
    assert_eq!(cfg.model, "env/model");
    assert_eq!(cfg.limits.max_steps, 4);
    assert_eq!(cfg.limits.context_tokens, 99);
    assert_eq!(cfg.sources.len(), 3);
    assert_eq!(cfg.permissions.allow, vec!["shell"]);
    assert_eq!(cfg.providers["custom"].protocol.as_deref(), Some("openai"));
    assert_eq!(
        cfg.providers["custom"].api_key.as_deref(),
        Some("fixture-key")
    );
    assert!(!format!("{cfg:?}").contains("fixture-key"));
}

#[test]
fn config_rejects_invalid_values_without_exposing_secrets() {
    for value in [
        json!(null),
        json!({"temperature":3}),
        json!({"limits":{"maxSteps":0}}),
        json!({"providers":{"x":{"apiKey":null}}}),
        json!({"modes":{"x":{"name":"X","tools":"invalid"}}}),
        json!({"ui":{"theme":"blue"}}),
        json!({"providers":{"x":{"contextWindow":0}}}),
    ] {
        assert!(
            config::merge_layer(config::defaults().expect("defaults"), &value).is_err(),
            "{value}"
        );
    }
}

#[test]
fn settings_preserve_unknown_fields_disconnect_and_restrict_permissions() {
    let dir = tempfile::tempdir().expect("temp");
    let env = ConfigEnvironment::isolated(dir.path().into(), dir.path().into());
    fs::create_dir_all(env.config_dir()).expect("mkdir");
    fs::write(env.config_dir().join("config.json"),json!({"custom":{"keep":true},"providers":{"openai":{"apiKey":"fixture-key","models":["custom"]}}}).to_string()).expect("write");
    let path = config::save_provider(
        &env,
        "openai",
        &ProviderConfig {
            enabled: Some(false),
            ..Default::default()
        },
    )
    .expect("disconnect");
    let raw: Value = serde_json::from_slice(&fs::read(&path).expect("read")).expect("json");
    assert_eq!(raw["custom"]["keep"], true);
    assert_eq!(raw["providers"]["openai"]["models"], json!(["custom"]));
    assert!(raw["providers"]["openai"].get("apiKey").is_none());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(path).expect("stat").permissions().mode() & 0o777,
            0o600
        );
    }
}

#[test]
fn corrupt_global_configuration_is_not_overwritten() {
    let dir = tempfile::tempdir().expect("temp");
    let env = ConfigEnvironment::isolated(dir.path().into(), dir.path().into());
    fs::create_dir_all(env.config_dir()).expect("mkdir");
    let path = env.config_dir().join("config.json");
    fs::write(&path, "broken").expect("write");
    assert!(config::save_theme(&env, config::Theme::Light).is_err());
    assert_eq!(fs::read_to_string(path).expect("read"), "broken");
}

#[test]
fn local_provider_requires_explicit_connection() {
    let catalog = catalog::presets().expect("catalog");
    let mut p = ProviderConfig {
        base_url: Some("http://127.0.0.1:11434/v1".into()),
        ..Default::default()
    };
    assert!(!catalog::is_connected("local", &p, &catalog));
    p.enabled = Some(true);
    assert!(catalog::is_connected("local", &p, &catalog));
    p.api_key = Some("fixture".into());
    p.enabled = Some(false);
    assert!(!catalog::is_connected("local", &p, &catalog));
}

#[test]
fn session_roundtrip_updates_metadata_and_preserves_usage() {
    let root = tempfile::tempdir().expect("temp");
    let ws = root.path().join("İstanbul😀");
    fs::create_dir(&ws).expect("mkdir");
    let store = SessionStore::new(ws.clone(), &root.path().join("home"));
    let messages = vec![ChatMessage::User {
        content: "hello".into(),
    }];
    let first = store
        .save(
            &messages,
            SaveSession {
                title: "First".into(),
                model: "local/test".into(),
                mode: "build".into(),
                usage: Some(Usage {
                    input_tokens: Some(12),
                    output_tokens: Some(3),
                }),
                ..Default::default()
            },
        )
        .expect("save");
    let second = store
        .save(
            &messages,
            SaveSession {
                id: Some(first.id.clone()),
                title: "".into(),
                model: "local/test".into(),
                mode: "plan".into(),
                ..Default::default()
            },
        )
        .expect("save");
    assert_eq!(first.created_at, second.created_at);
    assert_eq!(second.title, "First");
    assert_eq!(
        store
            .load(&first.id)
            .expect("load")
            .usage
            .expect("usage")
            .input_tokens,
        Some(12)
    );
    fs::write(store.path().join("broken.json"), "{").expect("write");
    assert_eq!(store.list().expect("list").len(), 1);
    assert_eq!(
        store.latest().expect("latest").expect("data").meta.mode,
        "plan"
    );
    assert!(store.load("../escape").is_err());
    assert!(store.delete("bad/id").is_err());
    assert!(
        store
            .save(
                &messages,
                SaveSession {
                    id: Some("../escape".into()),
                    ..Default::default()
                }
            )
            .is_err()
    );
    store.delete(&first.id).expect("delete");
    assert!(store.latest().expect("latest").is_none());
}

#[test]
fn workspace_sandbox_rejects_traversal_and_sibling_prefixes() {
    let root = tempfile::tempdir().expect("temp");
    let ws = root.path().join("work");
    fs::create_dir(&ws).expect("mkdir");
    assert_eq!(
        paths::resolve_inside(&ws, "src/new.rs").expect("inside"),
        ws.join("src/new.rs")
    );
    assert_eq!(paths::resolve_inside(&ws, ".").expect("root"), ws);
    assert!(paths::resolve_inside(&ws, "../work-other/file").is_err());
    assert!(paths::resolve_inside(&ws, "/etc/passwd").is_err());
    assert!(paths::resolve_inside(Path::new("relative"), ".").is_err());
}

#[cfg(unix)]
#[test]
fn sandbox_rejects_symlink_escapes_and_dangling_links() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().expect("temp");
    let ws = root.path().join("work");
    let outside = root.path().join("outside");
    fs::create_dir(&ws).expect("mkdir");
    fs::create_dir(&outside).expect("mkdir");
    symlink(&outside, ws.join("link")).expect("symlink");
    symlink(outside.join("missing"), ws.join("dangling")).expect("symlink");
    assert!(paths::resolve_inside(&ws, "link/new/file").is_err());
    assert!(paths::resolve_inside(&ws, "dangling").is_err());
}
