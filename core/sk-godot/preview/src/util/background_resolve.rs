use crate::model::PreviewBackground;
use godot::builtin::{Color, VarDictionary};
use sk_godot_manifest::util::{ManifestReadExt, read_number_list};

pub(crate) fn resolve_background(manifest: &VarDictionary) -> PreviewBackground {
    let mut background = Color::BLACK;
    let mut has_ibl = false;
    let scene_block = manifest.read_section("scene");
    for item in scene_block.read_sections("environments") {
        let source = item.read_section("source");
        match source.read_text("type").as_str() {
            "color" => {
                let rgb = source
                    .get("color")
                    .map(|color| read_number_list(&color))
                    .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
                if rgb.len() >= 3 {
                    background = Color::from_rgb(rgb[0] as f32, rgb[1] as f32, rgb[2] as f32);
                }
            }
            "custom" => has_ibl = true,
            _ => {}
        }
    }
    PreviewBackground {
        color: background,
        has_ibl,
    }
}
