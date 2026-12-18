use godot::classes::Node;
use godot::obj::Gd;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ClonerSources {
    pub(crate) slot_count: i64,
    pub(crate) meshes: Vec<Gd<Node>>,
}
