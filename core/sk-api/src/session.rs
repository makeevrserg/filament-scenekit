use prost::Message;
use sk_core::{Scene, Value};

use crate::v1::command::Action;
use crate::v1::{Command, Frame};

pub struct Session {
    json: String,
    scene: Scene,
    parents: Vec<Option<usize>>,
}

impl Session {
    pub fn load(json: impl Into<String>) -> Result<Self, serde_json::Error> {
        let json = json.into();
        let scene = Scene::from_json(&json)?;
        let mut parents = vec![None; scene.manifest().nodes.len()];
        for (i, node) in scene.manifest().nodes.iter().enumerate() {
            for &child in &node.children {
                if let Some(slot) = parents.get_mut(child) {
                    *slot = Some(i);
                }
            }
        }
        Ok(Self { json, scene, parents })
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn tick(&mut self, dt_seconds: f32) {
        self.scene.tick(dt_seconds);
    }

    pub fn apply(&mut self, command: Command) -> Result<(), String> {
        match command.action.ok_or_else(|| "empty command".to_string())? {
            Action::SetNumber(set) => self.scene.set_binding(&set.id, Value::Number(set.value)),
            Action::SetBool(set) => self.scene.set_binding(&set.id, Value::Bool(set.value)),
            Action::SetText(set) => self.scene.set_binding(&set.id, Value::Text(set.value)),
            Action::Fire(fire) => self.scene.fire(&fire.id),
            Action::Reset(_) => {
                self.scene = Scene::from_json(&self.json).map_err(|error| error.to_string())?;
                Ok(())
            }
        }
    }

    pub fn apply_encoded(&mut self, command: &[u8]) -> Result<(), String> {
        let command = Command::decode(command).map_err(|error| error.to_string())?;
        self.apply(command)
    }

    pub fn frame(&mut self, module_colors: bool, data: &mut Vec<u8>) -> Frame {
        crate::frame::build(&mut self.scene, &self.parents, module_colors, data)
    }
}
