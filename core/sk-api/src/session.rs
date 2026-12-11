use std::sync::Arc;

use prost::Message;
use sk_core::{Prepared, Scene, Value};

use crate::frame::{Published, Publisher};
use crate::v1::command::Action;
use crate::v1::{Command, SceneDescription};

pub struct Session {
    prepared: Arc<Prepared>,
    initial: Scene,
    scene: Scene,
    publisher: Publisher,
    is_pristine: bool,
}

impl Session {
    pub fn load(json: impl AsRef<str>) -> Result<Self, serde_json::Error> {
        let prepared = Arc::new(Prepared::from_json(json.as_ref())?);
        let initial = Scene::from_prepared(Arc::clone(&prepared));
        let publisher = Publisher::new(prepared.manifest());
        Ok(Self { scene: initial.clone(), initial, prepared, publisher, is_pristine: true })
    }

    pub fn build_description(&self) -> SceneDescription {
        crate::description::build(&self.prepared)
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn tick(&mut self, dt_seconds: f32) {
        self.is_pristine = false;
        self.scene.tick(dt_seconds);
    }

    pub fn apply(&mut self, command: Command) -> Result<(), String> {
        let action = command.action.ok_or_else(|| "empty command".to_string())?;
        self.is_pristine &= matches!(action, Action::SetMotion(_) | Action::Reset(_));
        match action {
            Action::SetNumber(set) => self.scene.set_binding(&set.id, Value::Number(set.value)),
            Action::SetBool(set) => self.scene.set_binding(&set.id, Value::Bool(set.value)),
            Action::SetText(set) => self.scene.set_binding(&set.id, Value::Text(set.value)),
            Action::Fire(fire) => self.scene.fire(&fire.id),
            Action::Reset(_) => {
                self.scene.clone_from(&self.initial);
                self.publisher.mark_scene_replaced();
                self.is_pristine = true;
                Ok(())
            }
            Action::SetMotion(set) => {
                self.update_motion(&set.datablocks);
                Ok(())
            }
        }
    }

    fn update_motion(&mut self, positions: &[u32]) {
        let blocks = &self.prepared.manifest().datablocks;
        let datablocks: Vec<String> = positions.iter().filter_map(|&position| blocks.get(position as usize)).map(|block| block.uid.clone()).collect();
        self.initial.update_motion_datablocks(datablocks.clone());
        if self.is_pristine {
            self.scene.clone_from(&self.initial);
            self.publisher.mark_scene_replaced();
        } else {
            self.scene.update_motion_datablocks(datablocks);
        }
    }

    pub fn apply_encoded(&mut self, command: &[u8]) -> Result<(), String> {
        let command = Command::decode(command).map_err(|error| error.to_string())?;
        self.apply(command)
    }

    pub fn update_frame(&mut self, module_colors: bool) -> Published<'_> {
        self.publisher.publish(&mut self.scene, module_colors)
    }

    pub fn frame_data(&self) -> &[u8] {
        self.publisher.data()
    }
}
