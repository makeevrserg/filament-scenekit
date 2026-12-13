#![expect(
    unsafe_code,
    reason = "godot-rust gdextension entry point requires unsafe impl ExtensionLibrary"
)]

use godot::init::{ExtensionLibrary, gdextension};

struct SceneKitExtension;

#[gdextension]
// SAFETY: SceneKitExtension is the GDExtension entry point required by godot-rust.
unsafe impl ExtensionLibrary for SceneKitExtension {}
