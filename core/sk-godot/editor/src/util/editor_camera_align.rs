use godot::classes::{EditorInterface, Node3D};
use godot::obj::{Gd, Singleton};
use sk_godot_scriptvalue::util::GdExt;

pub(crate) fn align_editor_camera(scene: &Gd<Node3D>) {
    if !scene.is_instance_valid() || !scene.is_inside_tree() {
        return;
    }
    let Some(viewport) = EditorInterface::singleton().get_editor_viewport_3d_ex().done() else {
        return;
    };
    let Some(mut editor_camera) = viewport.get_camera_3d() else {
        return;
    };
    let mut scene = scene.clone();
    let preview = scene
        .call("preview", &[])
        .try_to::<Gd<godot::classes::Object>>()
        .ok();
    let scene_camera = preview.filter(|preview| {
        preview.clone().call("has_scene_camera", &[]).booleanize()
    });
    let transform = if let Some(mut preview) = scene_camera {
        let local = preview.call("scene_camera_transform", &[]);
        match local.try_to::<godot::builtin::Transform3D>() {
            Ok(local) => scene.get_global_transform() * local,
            Err(error) => {
                godot::global::godot_warn!("SceneKit: scene camera transform is invalid: {error}");
                return;
            }
        }
    } else {
        let path = scene.read_property("active_camera");
        let node = path
            .try_to::<godot::builtin::NodePath>()
            .ok()
            .and_then(|path| scene.get_node_or_null(&path))
            .and_then(|node| node.try_cast::<godot::classes::Camera3D>().ok());
        match node {
            Some(camera) => camera.get_global_transform(),
            None => return,
        }
    };
    editor_camera.set_global_transform(transform);
}
