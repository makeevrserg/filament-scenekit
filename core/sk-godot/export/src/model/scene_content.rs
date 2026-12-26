use godot::builtin::{Array, NodePath, VarDictionary};
use godot::obj::Gd;
use sk_godot_binding::resource::{SkBinding, SkEvent};
use sk_godot_environment::resource::{SkEnvironment, SkRenderSettings};
use sk_godot_graph::resource::SkGraph;
use sk_godot_material::resource::SkMaterial;
use sk_godot_statemachine::resource::SkLayer;

#[derive(Debug, Clone)]
pub struct SceneContent {
    pub animation_player: NodePath,
    pub active_camera: NodePath,
    pub bindings: Array<Option<Gd<SkBinding>>>,
    pub binding_values: VarDictionary,
    pub events: Array<Option<Gd<SkEvent>>>,
    pub layers: Array<Option<Gd<SkLayer>>>,
    pub graph: Option<Gd<SkGraph>>,
    pub environment: Option<Gd<SkEnvironment>>,
    pub render: Option<Gd<SkRenderSettings>>,
    pub materials: Array<Option<Gd<SkMaterial>>>,
}
