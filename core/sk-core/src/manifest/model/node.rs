use crate::math::model::Vec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Node {
    pub uid: String,
    pub kind: String,
    pub name: String,
    pub translation: Vec3,
    pub rotation: [f32; 4],
    pub scale: Vec3,
    pub rotation_euler: Option<Vec3>,
    pub rotation_order: Option<String>,
    pub children: Vec<usize>,
    pub visible: bool,
    pub datablock: Option<String>,
    pub light: Option<String>,
    pub camera: Option<String>,
    pub generator: Option<String>,
    pub effector: Option<String>,
    pub field: Option<String>,
    pub deformer: Option<String>,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            uid: String::new(),
            kind: String::new(),
            name: String::new(),
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            rotation_euler: None,
            rotation_order: None,
            children: Vec::new(),
            visible: true,
            datablock: None,
            light: None,
            camera: None,
            generator: None,
            effector: None,
            field: None,
            deformer: None,
        }
    }
}
