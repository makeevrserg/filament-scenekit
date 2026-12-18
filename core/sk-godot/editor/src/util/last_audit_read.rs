use godot::builtin::VarDictionary;
use godot::classes::Node3D;
use godot::obj::Gd;
use sk_godot_manifest::util::read_variant_dictionary;
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn read_last_audit(scene: &Gd<Node3D>) -> Option<VarDictionary> {
    read_variant_dictionary(&scene.read_property("last_audit"))
}
