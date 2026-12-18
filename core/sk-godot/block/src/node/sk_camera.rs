use godot::builtin::{GString, NodePath};
use godot::classes::{Camera3D, ICamera3D};
use godot::obj::Base;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Camera3D, rename = SKCamera)]
pub struct SkCamera {
    base: Base<Camera3D>,
    #[export]
    uid: GString,
    #[export(range = (0.1, 64.0, 0.01, or_greater))]
    #[init(val = 16.0)]
    aperture: f64,
    #[export]
    #[var(rename = focusTarget)]
    focus_target: NodePath,
}

#[godot_api]
impl SkCamera {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }
}

#[godot_api]
impl ICamera3D for SkCamera {
    fn enter_tree(&mut self) {
        self.ensure_uid();
    }
}
