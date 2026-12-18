use godot::builtin::Array;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_environment::resource::{SkEnvironment, SkRenderSettings};
use sk_godot_graph::resource::SkGraph;
use sk_godot_material::resource::SkMaterial;

#[derive(Debug, Clone)]
pub struct AuditedScene {
    pub node: Gd<Node>,
    pub environment: Option<Gd<SkEnvironment>>,
    pub render: Option<Gd<SkRenderSettings>>,
    pub materials: Array<Option<Gd<SkMaterial>>>,
    pub graph: Option<Gd<SkGraph>>,
}
