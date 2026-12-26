use godot::builtin::VarDictionary;
use godot::global::{godot_error, godot_print};
use sk_godot_manifest::util::ManifestReadExt;

pub(crate) fn print_first_frame(report: &VarDictionary) {
    let section = report.read_section("first_frame");
    if section.is_empty() {
        return;
    }
    let output = section.read_text("output");
    if section.read_number("code", -1.0) == 0.0 {
        godot_print!("SceneKit: first frame, {output}");
    } else {
        godot_error!("SceneKit: first frame failed: {output}");
    }
}
