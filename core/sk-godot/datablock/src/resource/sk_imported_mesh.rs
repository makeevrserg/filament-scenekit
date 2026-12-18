use godot::builtin::GString;
use godot::classes::{Mesh, Resource};
use godot::obj::{Base, Gd, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKImportedMesh)]
pub struct SkImportedMesh {
    base: Base<Resource>,
    #[export]
    uid: GString,
    #[export]
    #[var(set = set_mesh)]
    mesh: Option<Gd<Mesh>>,
}

#[godot_api]
impl SkImportedMesh {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn set_mesh(&mut self, value: Option<Gd<Mesh>>) {
        self.mesh = value;
        self.base_mut().emit_changed();
    }
}
