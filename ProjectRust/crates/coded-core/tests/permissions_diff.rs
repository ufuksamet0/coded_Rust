#![allow(clippy::expect_used)]
use coded_core::{
    config, diff, modes,
    permissions::{Authorization, PermissionEngine},
    types::{PermissionAnswer, PermissionCategory as Category, PermissionPolicy, ToolSelection},
};
use serde_json::{Value, json};

#[test]
fn diff_output_matches_original_oracle() {
    let fixture: Value =
        serde_json::from_str(include_str!("original-fixtures.json")).expect("fixture");
    for row in fixture["diffs"].as_array().expect("diffs") {
        let a = row["before"].as_str().expect("before");
        let b = row["after"].as_str().expect("after");
        assert_eq!(
            serde_json::to_value(diff::diff_lines(a, b)).expect("json"),
            row["lines"]
        );
        assert_eq!(
            serde_json::to_value(diff::diff_stat(a, b)).expect("json"),
            row["stat"]
        );
        assert_eq!(
            diff::unified_diff(a, b, Default::default()),
            row["unified"].as_str().expect("unified")
        );
    }
}

#[test]
fn large_diff_is_bounded_and_counts_full_change() {
    let before = (0..2000)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let after = (0..2000)
        .map(|i| format!("changed {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let result = diff::unified_diff(
        &before,
        &after,
        diff::UnifiedOptions {
            max_lines: 50,
            ..Default::default()
        },
    );
    assert!(result.ends_with("… diff truncated …"));
    assert_eq!(result.lines().count(), 54);
    assert_eq!(
        diff::diff_stat(&before, &after),
        diff::DiffStat {
            added: 2000,
            removed: 2000
        }
    );
}

#[test]
fn plan_restrictions_override_yolo_and_config_allow_cannot_restore_missing_tools() {
    let cfg = config::defaults().expect("config");
    let plan = modes::get_mode(&cfg, "plan").expect("mode");
    let engine = PermissionEngine::new(
        plan,
        config::PermissionRules {
            allow: vec!["write".into()],
            deny: vec![],
        },
        true,
        true,
    );
    assert!(matches!(
        engine.decide("write_file", Category::Write, true),
        Authorization::Denied(_)
    ));
    assert_eq!(
        engine.decide("read_file", Category::Read, true),
        Authorization::Allowed
    );
}

#[test]
fn configuration_deny_wins_over_auto_allow_policy_and_session_grants() {
    let cfg = config::defaults().expect("config");
    let build = modes::get_mode(&cfg, "build").expect("mode");
    let mut engine = PermissionEngine::new(
        build,
        config::PermissionRules {
            allow: vec!["read".into()],
            deny: vec!["read_file".into()],
        },
        true,
        true,
    );
    assert_eq!(
        engine.answer("read_file", PermissionAnswer::Always),
        Authorization::Allowed
    );
    assert!(matches!(
        engine.decide("read_file", Category::Read, true),
        Authorization::Denied(_)
    ));
}

#[test]
fn approval_memory_reset_and_mode_updates() {
    let cfg = config::defaults().expect("config");
    let mut build = modes::get_mode(&cfg, "build").expect("mode");
    let mut engine = PermissionEngine::new(build.clone(), Default::default(), false, false);
    assert_eq!(
        engine.decide("run_command", Category::Shell, true),
        Authorization::NeedsApproval
    );
    assert!(
        matches!(engine.decide("run_command",Category::Shell,false),Authorization::Denied(ref s) if s.contains("per-command approval"))
    );
    assert_eq!(
        engine.answer("run_command", PermissionAnswer::Allow),
        Authorization::Allowed
    );
    assert_eq!(
        engine.decide("run_command", Category::Shell, true),
        Authorization::NeedsApproval
    );
    engine.answer("run_command", PermissionAnswer::Always);
    assert_eq!(
        engine.decide("run_command", Category::Shell, true),
        Authorization::NeedsApproval
    );
    build.permissions.shell = PermissionPolicy::Deny;
    engine.update_mode(build.clone());
    assert!(matches!(
        engine.decide("run_command", Category::Shell, true),
        Authorization::Denied(_)
    ));
    build.permissions.shell = PermissionPolicy::Ask;
    engine.update_mode(build);
    engine.reset_session_approvals();
    assert_eq!(
        engine.decide("run_command", Category::Shell, true),
        Authorization::NeedsApproval
    );
}

#[test]
fn custom_modes_replace_existing_ids_and_keep_original_defaults() {
    let cfg=config::merge_layer(config::defaults().expect("config"),&json!({"modes":{"build":{"name":"Custom Build","tools":["read_file"]},"review":{"name":"Review"}}})).expect("merge");
    let modes = modes::list_modes(&cfg).expect("modes");
    assert_eq!(modes.len(), 3);
    let build = &modes[0];
    assert_eq!(build.name, "Custom Build");
    assert!(matches!(build.tools, ToolSelection::Named(_)));
    assert_eq!(build.permissions.write, PermissionPolicy::Ask);
    assert_eq!(
        modes::get_mode(&cfg, "unknown").expect("fallback").name,
        "Custom Build"
    );
}

#[test]
fn shell_keeps_per_command_approval_with_broad_flags() {
    let cfg = config::defaults().expect("config");
    let build = modes::get_mode(&cfg, "build").expect("mode");
    let engine = PermissionEngine::new(
        build,
        config::PermissionRules {
            allow: vec!["shell".into(), "run_command".into()],
            deny: vec![],
        },
        true,
        true,
    );
    assert_eq!(
        engine.decide("run_command", Category::Shell, true),
        Authorization::NeedsApproval
    );
    assert!(matches!(
        engine.decide("run_command", Category::Shell, false),
        Authorization::Denied(_)
    ));
}
