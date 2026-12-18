#![expect(
    unsafe_code,
    reason = "godot-rust gdextension entry point requires unsafe impl ExtensionLibrary"
)]

use godot::init::{ExtensionLibrary, InitStage, gdextension};
use sk_godot_export::object::SkExportJob;

extern crate sk_godot_audit;
extern crate sk_godot_binding;
extern crate sk_godot_block;
extern crate sk_godot_cli;
extern crate sk_godot_datablock;
extern crate sk_godot_editor;
extern crate sk_godot_environment;
extern crate sk_godot_graph;
extern crate sk_godot_hud;
extern crate sk_godot_manifest;
extern crate sk_godot_material;
extern crate sk_godot_preview;
extern crate sk_godot_scene;
extern crate sk_godot_schema;
extern crate sk_godot_scriptvalue;
extern crate sk_godot_shader;
extern crate sk_godot_simulation;
extern crate sk_godot_statemachine;

struct SceneKitExtension;

#[gdextension]
// SAFETY: SceneKitExtension is the GDExtension entry point required by godot-rust.
unsafe impl ExtensionLibrary for SceneKitExtension {
    fn on_stage_deinit(stage: InitStage) {
        if stage == InitStage::Scene {
            SkExportJob::abort_all();
        }
    }
}
