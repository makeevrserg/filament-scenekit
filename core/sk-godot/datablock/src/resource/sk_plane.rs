use godot::builtin::{GString, Vector2, Vector2i};
use godot::classes::Resource;
use godot::obj::{Base, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKPlane)]
pub struct SkPlane {
    base: Base<Resource>,
    #[export]
    uid: GString,
    #[export]
    #[var(set = set_size)]
    #[init(val = Vector2::new(1.0, 1.0))]
    size: Vector2,
    #[export]
    #[var(set = set_segments)]
    #[init(val = Vector2i::new(1, 1))]
    segments: Vector2i,
    #[export]
    #[var(hint = ENUM, hint_string = "posY,negY,posX,negX,posZ,negZ", set = set_orientation)]
    #[init(val = GString::from("posY"))]
    orientation: GString,
}

#[godot_api]
impl SkPlane {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn set_size(&mut self, value: Vector2) {
        self.size = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_segments(&mut self, value: Vector2i) {
        self.segments = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_orientation(&mut self, value: GString) {
        self.orientation = value;
        self.base_mut().emit_changed();
    }
}
