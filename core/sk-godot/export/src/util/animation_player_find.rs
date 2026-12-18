use crate::model::SceneContent;
use godot::classes::{AnimationPlayer, Node3D};
use godot::obj::Gd;

pub(crate) fn find_animation_player(
    scene: &Gd<Node3D>,
    content: Option<&SceneContent>,
) -> Option<Gd<AnimationPlayer>> {
    if let Some(content) = content {
        let path = &content.animation_player;
        if !path.is_empty() {
            let player = scene
                .get_node_or_null(path)
                .and_then(|node| node.try_cast::<AnimationPlayer>().ok());
            if player.is_some() {
                return player;
            }
        }
    }
    scene
        .get_children()
        .iter_shared()
        .find_map(|child| child.try_cast::<AnimationPlayer>().ok())
}
