use coded_core::{CodedError, ErrorCode, Result, config::ConfigEnvironment, session::atomic_json};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowState {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}
impl Default for WindowState {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 1200.0,
            height: 800.0,
            maximized: false,
        }
    }
}
impl WindowState {
    /// Electron stores outer bounds; egui's resize command takes content size.
    pub fn restored_inner_size(
        &self,
        viewport: &eframe::egui::ViewportInfo,
    ) -> Option<eframe::egui::Vec2> {
        let outer = viewport.outer_rect?;
        let inner = viewport.inner_rect?;
        let chrome = outer.size() - inner.size();
        let size = eframe::egui::vec2(self.width, self.height) - chrome;
        (size.is_finite() && size.x > 0.0 && size.y > 0.0)
            .then_some(size.max(eframe::egui::vec2(320.0, 240.0)))
    }

    pub fn observe(&mut self, viewport: &eframe::egui::ViewportInfo) {
        // Minimized bounds can be zero or OS sentinel coordinates. Unknown
        // geometry (for example on Wayland) must preserve the previous state.
        if viewport.minimized == Some(true) {
            return;
        }
        if let Some(rect) = viewport.outer_rect
            && rect.is_finite()
            && rect.width() > 0.0
            && rect.height() > 0.0
        {
            self.x = Some(rect.min.x);
            self.y = Some(rect.min.y);
            self.width = rect.width();
            self.height = rect.height();
        }
        if let Some(maximized) = viewport.maximized {
            self.maximized = maximized;
        }
    }
}
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    #[serde(default)]
    pub window_state: WindowState,
    #[serde(default)]
    pub recent_workspaces: Vec<String>,
    #[serde(default)]
    pub config: Value,
    #[serde(flatten)]
    pub other: serde_json::Map<String, Value>,
}
pub struct PreferenceStore {
    pub path: PathBuf,
    pub data: Preferences,
}
impl PreferenceStore {
    pub fn load(env: &ConfigEnvironment) -> Result<Self> {
        // Explicit CODED_HOME isolates every Rust frontend during tests/development.
        let path = if env.get("CODED_HOME").is_some() {
            env.config_dir().join("coded-desktop.json")
        } else {
            #[cfg(target_os = "macos")]
            let base = env.home.join("Library/Application Support");
            #[cfg(target_os = "windows")]
            let base = std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| env.home.join("AppData/Roaming"));
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| env.home.join(".config"));
            let candidates = [
                base.join("Coded/coded-desktop.json"),
                base.join("coded/coded-desktop.json"),
                base.join("@coded/desktop/coded-desktop.json"),
            ];
            candidates
                .iter()
                .find(|p| p.exists())
                .cloned()
                .unwrap_or_else(|| candidates[0].clone())
        };
        let data = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Config,
                    "Desktop preferences contain invalid JSON.",
                    e,
                )
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Preferences::default(),
            Err(e) => {
                return Err(CodedError::caused_by(
                    ErrorCode::Config,
                    "Could not read desktop preferences.",
                    e,
                ));
            }
        };
        Ok(Self { path, data })
    }
    pub fn save(&self) -> Result<()> {
        atomic_json(&self.path, &self.data, true)
    }
    pub fn add_recent(&mut self, workspace: String) -> Result<()> {
        self.data.recent_workspaces.retain(|w| w != &workspace);
        self.data.recent_workspaces.insert(0, workspace);
        self.data.recent_workspaces.truncate(10);
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Pos2, Rect, ViewportInfo, vec2};

    #[test]
    fn outer_bounds_roundtrip_does_not_accumulate_window_chrome() {
        let mut state = WindowState::default();
        for _ in 0..4 {
            let measured = ViewportInfo {
                outer_rect: Some(Rect::from_min_size(
                    Pos2::new(40.0, 60.0),
                    vec2(1200.0, 828.0),
                )),
                inner_rect: Some(Rect::from_min_size(
                    Pos2::new(40.0, 88.0),
                    vec2(1200.0, 800.0),
                )),
                maximized: Some(false),
                ..Default::default()
            };
            assert_eq!(
                state.restored_inner_size(&measured),
                Some(vec2(1200.0, 772.0))
            );
            state.observe(&ViewportInfo {
                outer_rect: Some(Rect::from_min_size(
                    Pos2::new(40.0, 60.0),
                    vec2(1200.0, 800.0),
                )),
                ..measured
            });
            assert_eq!((state.width, state.height), (1200.0, 800.0));
        }
        let saved = serde_json::to_value(&state).unwrap_or_default();
        assert_eq!(saved["width"], 1200.0);
        assert_eq!(saved["height"], 800.0);
        assert_eq!(saved["x"], 40.0);
        assert_eq!(saved["y"], 60.0);
        state.observe(&ViewportInfo {
            outer_rect: Some(Rect::from_min_size(
                Pos2::new(-32000.0, -32000.0),
                vec2(0.0, 0.0),
            )),
            minimized: Some(true),
            ..Default::default()
        });
        state.observe(&ViewportInfo::default());
        assert_eq!(serde_json::to_value(&state).unwrap_or_default(), saved);
    }
}
