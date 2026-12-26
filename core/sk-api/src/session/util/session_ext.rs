use crate::description::util::build_description;
use crate::frame::model::Published;
use crate::session::model::{PreparedSession, Session, SessionError};
use crate::v1::command::Action;
use crate::v1::{Command, SceneDescription};
use prost::Message;
use sk_core::scene::model::Scene;
use sk_core::value::model::Value;
use std::time::Duration;

impl Session {
    pub fn load(json: impl AsRef<str>) -> Result<Self, SessionError> {
        Ok(PreparedSession::load(json, &[])?.start(&[]))
    }

    fn snapshot_initial(&mut self) {
        if self.initial.is_none() {
            self.initial = Some(self.scene.clone());
        }
    }

    pub fn update_motion(&mut self, positions: &[u32]) {
        let blocks = &self.prepared.manifest().datablocks;
        let datablocks: Vec<String> = positions
            .iter()
            .filter_map(|&position| blocks.get(position as usize))
            .map(|block| block.uid.clone())
            .collect();
        if self.is_pristine && self.slots.is_empty() {
            self.scene.update_motion_datablocks(datablocks);
            self.initial = None;
            self.publisher.mark_scene_replaced();
        } else {
            if let Some(initial) = self.initial.as_mut() {
                initial.update_motion_datablocks(datablocks.clone());
            }
            for slot in self.slots.values_mut() {
                slot.update_motion_datablocks(datablocks.clone());
            }
            self.scene.update_motion_datablocks(datablocks);
        }
    }

    pub fn select_slot(&mut self, slot_id: impl AsRef<str>) -> bool {
        let slot_id = slot_id.as_ref();
        if self.active_slot == slot_id {
            return false;
        }
        match self.slots.remove(slot_id) {
            Some(next_scene) => {
                if self.is_pristine {
                    self.scene = next_scene;
                } else {
                    let previous_slot = std::mem::take(&mut self.active_slot);
                    let previous_scene = std::mem::replace(&mut self.scene, next_scene);
                    self.slots.insert(previous_slot, previous_scene);
                }
                self.is_pristine = false;
            }
            None => {
                if !self.is_pristine {
                    self.snapshot_initial();
                    let Some(initial) = self.initial.as_ref() else {
                        return false;
                    };
                    let fresh = initial.clone();
                    let previous_slot = std::mem::take(&mut self.active_slot);
                    let previous_scene = std::mem::replace(&mut self.scene, fresh);
                    self.slots.insert(previous_slot, previous_scene);
                    self.is_pristine = true;
                }
            }
        }
        self.active_slot = slot_id.to_string();
        self.publisher.mark_scene_replaced();
        true
    }

    pub fn drop_slot(&mut self, slot_id: impl AsRef<str>) -> bool {
        let slot_id = slot_id.as_ref();
        if self.active_slot == slot_id {
            if let Some(initial) = self.initial.as_ref() {
                self.scene.clone_from(initial);
            }
            self.is_pristine = true;
            self.publisher.mark_scene_replaced();
            return true;
        }
        self.slots.remove(slot_id);
        false
    }

    pub fn build_description(&self) -> SceneDescription {
        build_description(&self.prepared)
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn tick(&mut self, dt: Duration) {
        self.snapshot_initial();
        self.is_pristine = false;
        self.scene.tick(dt);
    }

    pub fn apply(&mut self, command: Command) -> Result<(), SessionError> {
        let action = command.action.ok_or(SessionError::EmptyCommand)?;
        let is_mutating = !matches!(action, Action::SetMotion(_) | Action::Reset(_));
        if is_mutating {
            self.snapshot_initial();
            self.is_pristine = false;
        }
        match action {
            Action::SetNumber(set) => {
                self.scene.set_binding(&set.id, Value::Number(set.value))?;
            }
            Action::SetBool(set) => {
                self.scene.set_binding(&set.id, Value::Bool(set.value))?;
            }
            Action::SetText(set) => {
                self.scene.set_binding(&set.id, Value::Text(set.value))?;
            }
            Action::Fire(fire) => self.scene.fire(&fire.id)?,
            Action::Reset(_) => {
                if let Some(initial) = self.initial.as_ref() {
                    self.scene.clone_from(initial);
                }
                self.publisher.mark_scene_replaced();
                self.is_pristine = true;
            }
            Action::SetMotion(set) => self.update_motion(&set.datablocks),
        }
        Ok(())
    }

    pub fn apply_encoded(&mut self, command: &[u8]) -> Result<(), SessionError> {
        let command = Command::decode(command).map_err(|error| SessionError::DecodeCommand {
            source: Box::new(error),
        })?;
        self.apply(command)
    }

    pub fn update_frame(&mut self, module_colors: bool) -> Published<'_> {
        self.publisher.publish(&mut self.scene, module_colors)
    }

    pub fn frame_data(&self) -> &[u8] {
        self.publisher.data()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v1::{Reset, SetNumber};

    fn command(action: Action) -> Command {
        Command {
            action: Some(action),
        }
    }

    #[test]
    fn reset_restores_initial_binding() {
        let json = r#"{"bindings":[{"id":"x","kind":"number","default":{"value":0.0}}]}"#;
        let mut session = Session::load(json).expect("load");
        session
            .apply(command(Action::SetNumber(SetNumber {
                id: "x".into(),
                value: 5.0,
            })))
            .expect("set");
        session.tick(Duration::from_millis(16));
        assert_eq!(session.scene().find_binding("x"), Some(Value::Number(5.0)));
        session
            .apply(command(Action::Reset(Reset {})))
            .expect("reset");
        assert_eq!(session.scene().find_binding("x"), Some(Value::Number(0.0)));
    }
}
