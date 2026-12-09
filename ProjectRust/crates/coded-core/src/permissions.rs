use crate::{
    config::PermissionRules,
    types::{ModeDefinition, PermissionAnswer, PermissionCategory, PermissionPolicy},
};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Authorization {
    Allowed,
    Denied(String),
    NeedsApproval,
}

#[derive(Debug)]
pub struct PermissionEngine {
    mode: ModeDefinition,
    rules: PermissionRules,
    session_allowed: HashSet<String>,
    yolo: bool,
    auto_approve: bool,
}

impl PermissionEngine {
    pub fn new(
        mode: ModeDefinition,
        rules: PermissionRules,
        yolo: bool,
        auto_approve: bool,
    ) -> Self {
        Self {
            mode,
            rules,
            session_allowed: HashSet::new(),
            yolo,
            auto_approve,
        }
    }
    pub fn update_mode(&mut self, mode: ModeDefinition) {
        self.mode = mode;
    }
    pub fn reset_session_approvals(&mut self) {
        self.session_allowed.clear();
    }
    pub fn decide(
        &self,
        name: &str,
        category: PermissionCategory,
        interactive: bool,
    ) -> Authorization {
        let category_name = match category {
            PermissionCategory::Read => "read",
            PermissionCategory::Write => "write",
            PermissionCategory::Shell => "shell",
            PermissionCategory::Network => "network",
        };
        let matches = |rules: &[String]| rules.iter().any(|s| s == name || s == category_name);
        if matches(&self.rules.deny) {
            return Authorization::Denied(format!("The project config denies \"{name}\"."));
        }
        if !self.mode.tools.contains(name) {
            let note = if category == PermissionCategory::Write {
                format!(
                    " {} mode is read-only; switch to Build mode to edit files.",
                    self.mode.name
                )
            } else {
                String::new()
            };
            return Authorization::Denied(format!(
                "Tool \"{name}\" is not available in {} mode.{note}",
                self.mode.name
            ));
        }
        // Arbitrary shell programs inherit OS-user privileges; a broad setting
        // must never stand in for approval of the exact command preview.
        if category == PermissionCategory::Shell {
            if self.mode.permissions.get(category) == PermissionPolicy::Deny {
                return Authorization::Denied(format!(
                    "{} mode does not allow shell actions.",
                    self.mode.name
                ));
            }
            return if interactive {
                Authorization::NeedsApproval
            } else {
                Authorization::Denied(
                    "Shell commands require an interactive, per-command approval.".into(),
                )
            };
        }
        if matches(&self.rules.allow)
            || self
                .mode
                .auto_allow
                .as_ref()
                .is_some_and(|a| a.iter().any(|s| s == name))
        {
            return Authorization::Allowed;
        }
        match self.mode.permissions.get(category) {
            PermissionPolicy::Allow => return Authorization::Allowed,
            PermissionPolicy::Deny => {
                return Authorization::Denied(if category == PermissionCategory::Write {
                    format!(
                        "{} mode is read-only. Switch to Build mode to edit files.",
                        self.mode.name
                    )
                } else {
                    format!(
                        "{} mode does not allow {category_name} actions.",
                        self.mode.name
                    )
                });
            }
            PermissionPolicy::Ask => {}
        }
        if self.session_allowed.contains(name) || self.yolo || self.auto_approve {
            return Authorization::Allowed;
        }
        if !interactive {
            return Authorization::Denied(format!(
                "\"{name}\" needs approval, but this is a non-interactive session. Re-run with --yes to allow it."
            ));
        }
        Authorization::NeedsApproval
    }
    pub fn answer(&mut self, name: &str, answer: PermissionAnswer) -> Authorization {
        match answer {
            PermissionAnswer::Allow => Authorization::Allowed,
            PermissionAnswer::Always => {
                if name != "run_command" {
                    self.session_allowed.insert(name.into());
                }
                Authorization::Allowed
            }
            PermissionAnswer::Deny => Authorization::Denied("The user denied this action.".into()),
        }
    }
}
