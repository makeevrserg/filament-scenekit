use crate::deformer::model::Deformer;
use crate::manifest::model::{
    BakedCurlPaths, BindingDef, Camera, Datablock, Effector, EventDef, Field, Generator, Image,
    Light, Node, SceneDef, Texture, Timeline,
};
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Manifest {
    pub nodes: Vec<Node>,
    pub datablocks: Vec<Datablock>,
    pub generators: Vec<Generator>,
    pub effectors: Vec<Effector>,
    pub fields: Vec<Field>,
    pub deformers: Vec<Deformer>,
    pub timelines: Vec<Timeline>,
    pub scene: SceneDef,
    pub bindings: Vec<BindingDef>,
    pub events: Vec<EventDef>,
    pub bindings_graph: Option<serde_json::Value>,
    pub lights: Vec<Light>,
    pub cameras: Vec<Camera>,
    pub active_camera: Option<String>,
    pub render_settings: serde_json::Value,
    pub textures: Vec<Texture>,
    pub images: Vec<Image>,
    pub baked_curl_paths: Vec<BakedCurlPaths>,
    pub baked_curl_path_uris: Vec<String>,
    pub baked_timelines_uri: Option<String>,
}
