use crate::util::is_scenekit_class;
use godot::classes::{Node, Node3D, SceneTree};
use godot::obj::Gd;

const SCENE_CLASS: &str = "SKScene";
const SCENES_GROUP: &str = "sk_scenes";

pub fn find_scenekit_scene(node: &Gd<Node>) -> Option<Gd<Node3D>> {
    if is_scenekit_class(node, SCENE_CLASS) {
        return node.clone().try_cast::<Node3D>().ok();
    }
    node.get_children()
        .iter_shared()
        .find_map(|child| find_scenekit_scene(&child))
}

pub fn find_edited_scene(root: &Gd<Node>) -> Option<Gd<Node3D>> {
    let tree = root.get_tree();
    tree.get_nodes_in_group(SCENES_GROUP)
        .iter_shared()
        .find(|node| node == root || root.is_ancestor_of(node))
        .and_then(|node| node.try_cast::<Node3D>().ok())
}

pub fn collect_scenekit_group_scenes(tree: &Gd<SceneTree>) -> Vec<Gd<Node>> {
    tree.get_nodes_in_group(SCENES_GROUP).iter_shared().collect()
}
