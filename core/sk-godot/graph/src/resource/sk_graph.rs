use crate::resource::SkGraphNode;
use godot::builtin::Array;
use godot::classes::Resource;
use godot::obj::{Base, Gd};
use godot::register::GodotClass;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKGraph)]
pub struct SkGraph {
    base: Base<Resource>,
    #[export]
    nodes: Array<Gd<SkGraphNode>>,
}
