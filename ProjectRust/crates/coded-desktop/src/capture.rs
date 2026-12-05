//! Opt-in development capture using the renderer's pre-swap screenshot callback.
//! Enable with --features capture and set CODED_CAPTURE_TO in an isolated home.
use eframe::egui;
use std::{fs::File, io::BufWriter, path::PathBuf};
#[derive(Default)]
pub struct Capture {
    frames: u8,
    requested: bool,
}
impl Capture {
    /// Opt-in semantic diagnostics, restricted to the explicitly isolated home.
    /// Input values are intentionally excluded, including password fields.
    pub fn trace_accessibility(
        &self,
        output: &egui::FullOutput,
        env: &coded_core::config::ConfigEnvironment,
    ) {
        let (Some(home), Some(path)) = (
            env.get("CODED_HOME").map(PathBuf::from),
            env.get("CODED_AX_TRACE_TO").map(PathBuf::from),
        ) else {
            return;
        };
        let Some(tree) = output.platform_output.accesskit_update.as_ref() else {
            return;
        };
        if !tree
            .nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::Dialog)
        {
            return;
        }
        let Ok(home) = home.canonicalize() else {
            return;
        };
        let Some(parent) = path.parent().and_then(|p| p.canonicalize().ok()) else {
            return;
        };
        if !parent.starts_with(home) || tree.nodes.len() > 5000 {
            return;
        }
        let nodes: Vec<_> = tree.nodes.iter().map(|(id, node)| serde_json::json!({
            "id":format!("{id:?}"),"role":format!("{:?}",node.role()),
            "label":node.label(),"bounds":node.bounds().map(|r|[r.x0,r.y0,r.x1,r.y1]),
            "children":node.children().iter().map(|id|format!("{id:?}")).collect::<Vec<_>>(),
            "hidden":node.is_hidden(),"clips_children":node.clips_children()
        })).collect();
        if coded_core::session::atomic_json(&path, &nodes, true).is_err() {
            eprintln!("Could not write isolated accessibility diagnostics.");
        }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        let Some(path) = std::env::var_os("CODED_CAPTURE_TO").map(PathBuf::from) else {
            return;
        };
        if self.requested {
            return;
        }
        self.frames = self.frames.saturating_add(1);
        if self.frames < 5 {
            ctx.request_repaint();
            return;
        }
        self.requested = true;
        let context = ctx.clone();
        ctx.request_screenshot(move |image| {
            let result = save(&path, &image);
            match result {
                Ok(()) => eprintln!("Captured native viewport: {}", path.display()),
                Err(error) => eprintln!("Native viewport capture failed: {error}"),
            }
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            context.request_repaint();
        });
    }
}
fn save(
    path: &std::path::Path,
    image: &egui::ColorImage,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut encoder = png::Encoder::new(
        BufWriter::new(File::create(path)?),
        image.width().try_into()?,
        image.height().try_into()?,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|pixel| pixel.to_array())
        .collect();
    encoder.write_header()?.write_image_data(&pixels)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;

    #[test]
    fn semantic_trace_omits_input_values_and_refuses_external_paths() {
        use egui::accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
        let home = tempfile::tempdir().expect("isolated home");
        let outside = tempfile::tempdir().expect("outside home");
        let mut env =
            coded_core::config::ConfigEnvironment::isolated(home.path().into(), home.path().into());
        env.set("CODED_HOME", home.path().to_string_lossy());
        let destination = home.path().join("tree.json");
        env.set("CODED_AX_TRACE_TO", destination.to_string_lossy());
        let mut dialog = Node::new(Role::Dialog);
        dialog.set_children(vec![NodeId(2)]);
        let mut password = Node::new(Role::PasswordInput);
        password.set_label("API key");
        password.set_value("never-log-this-fixture-key");
        let mut output = egui::FullOutput::default();
        output.platform_output.accesskit_update = Some(TreeUpdate {
            nodes: vec![(NodeId(1), dialog), (NodeId(2), password)],
            tree: Some(TreeInfo::new(NodeId(1))),
            tree_id: TreeId::ROOT,
            focus: NodeId(2),
        });
        Capture::default().trace_accessibility(&output, &env);
        let trace = std::fs::read_to_string(&destination).expect("trace");
        assert!(trace.contains("API key"));
        assert!(!trace.contains("never-log-this-fixture-key"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&destination)
                    .expect("metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        let external = outside.path().join("must-not-exist.json");
        env.set("CODED_AX_TRACE_TO", external.to_string_lossy());
        Capture::default().trace_accessibility(&output, &env);
        assert!(!external.exists());
    }
}
