use godot::classes::Node3D;
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn read_playing(scene: &Gd<Node3D>) -> bool {
    scene.read_property("playing").booleanize()
}

pub(crate) fn write_playing(scene: &Gd<Node3D>, is_playing: bool) {
    let mut scene = scene.clone();
    scene.set("playing", &is_playing.to_variant());
}
