//! Use the same installed UI/monospace font families as the original desktop.
//! Font files remain on the OS; none are redistributed in the application.
use eframe::egui;
use std::sync::Arc;
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[cfg(target_os = "macos")]
    let paths = (
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/SFNSMono.ttf",
    );
    #[cfg(target_os = "windows")]
    let paths = (
        "C:/Windows/Fonts/segoeui.ttf",
        "C:/Windows/Fonts/segoeuib.ttf",
        "C:/Windows/Fonts/consola.ttf",
    );
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let paths = (
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    );
    for (name, path, family, bold) in [
        ("coded-ui", paths.0, egui::FontFamily::Proportional, false),
        (
            "coded-bold",
            paths.1,
            egui::FontFamily::Name("coded-bold".into()),
            true,
        ),
        ("coded-mono", paths.2, egui::FontFamily::Monospace, false),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            let mut data = egui::FontData::from_owned(bytes);
            if bold {
                data.tweak.coords = egui::epaint::text::VariationCoords::new([(*b"wght", 700.0)]);
            }
            fonts.font_data.insert(name.into(), Arc::new(data));
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, name.into());
        }
    }
    let fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fonts
        .families
        .entry(egui::FontFamily::Name("coded-bold".into()))
        .or_insert(fallback);
    ctx.set_fonts(fonts);
}
