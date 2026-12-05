#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod app;
#[cfg(feature = "capture")]
mod capture;
mod completion;
mod fonts;
mod markdown;
mod prefs;
use coded_core::config::ConfigEnvironment;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env = ConfigEnvironment::capture()?;
    let preferences = prefs::PreferenceStore::load(&env)?;
    let state = &preferences.data.window_state;
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([state.width.max(320.0), state.height.max(240.0)])
        .with_maximized(state.maximized)
        .with_icon(eframe::icon_data::from_png_bytes(include_bytes!(
            "../../../assets/icon.png"
        ))?);
    if let (Some(x), Some(y)) = (state.x, state.y) {
        viewport = viewport.with_position([x, y]);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let initial = args
        .iter()
        .position(|s| s == "--cwd")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Coded",
        options,
        Box::new(move |cc| Ok(Box::new(app::CodedApp::new(cc, env, preferences, initial)))),
    )?;
    Ok(())
}
