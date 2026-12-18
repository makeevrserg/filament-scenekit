use godot::builtin::GString;
use godot::classes::Resource;
use godot::obj::{Base, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKSphere)]
pub struct SkSphere {
    base: Base<Resource>,
    #[export]
    uid: GString,
    #[export(range = (0.0001, 1000.0, 0.0001, or_greater))]
    #[var(set = set_radius)]
    #[init(val = 0.5)]
    radius: f64,
    #[export(range = (3.0, 128.0, 1.0, or_greater))]
    #[var(set = set_segments)]
    #[init(val = 16)]
    segments: i64,
    #[export]
    #[var(hint = ENUM, hint_string = "standard")]
    #[init(val = GString::from("standard"))]
    topology: GString,
}

#[godot_api]
impl SkSphere {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn set_radius(&mut self, value: f64) {
        self.radius = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_segments(&mut self, value: i64) {
        self.segments = value;
        self.base_mut().emit_changed();
    }
}
