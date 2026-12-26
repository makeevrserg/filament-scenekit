use crate::description::util::build_description;
use crate::frame::model::Publisher;
use crate::session::model::{PreparedSession, Session, SessionError};
use crate::v1::SceneDescription;
use sk_core::noise::perlin::Perlin;
use sk_core::scene::model::{Prepared, Scene};
use std::collections::HashMap;
use std::sync::Arc;

impl PreparedSession {
    pub fn load(json: impl AsRef<str>, curl_blobs: &[&[u8]]) -> Result<Self, SessionError> {
        Self::load_with_timelines(json, None, curl_blobs)
    }

    pub fn load_with_timelines(
        json: impl AsRef<str>,
        timelines_blob: Option<&[u8]>,
        curl_blobs: &[&[u8]],
    ) -> Result<Self, SessionError> {
        let prepared = Arc::new(Prepared::from_json_with_blobs(
            json.as_ref(),
            timelines_blob,
            curl_blobs,
        )?);
        Ok(Self { prepared })
    }

    pub fn add_curl_blobs(&mut self, curl_blobs: &[&[u8]]) -> Result<(), SessionError> {
        if curl_blobs.is_empty() {
            return Ok(());
        }
        let prepared = Arc::get_mut(&mut self.prepared).ok_or(SessionError::AlreadyStarted)?;
        prepared.add_curl_blobs(curl_blobs)?;
        Ok(())
    }

    pub fn build_description(&self) -> SceneDescription {
        build_description(&self.prepared)
    }

    pub fn start(&self, motion_datablocks: &[u32]) -> Session {
        let blocks = &self.prepared.manifest().datablocks;
        let datablocks: Vec<String> = motion_datablocks
            .iter()
            .filter_map(|&position| blocks.get(position as usize))
            .map(|block| block.uid.clone())
            .collect();
        let prepared = Arc::clone(&self.prepared);
        let scene = Scene::new_with_motion(Arc::clone(&prepared), Perlin::new(0), datablocks);
        let publisher = Publisher::new(prepared.manifest());
        Session {
            initial: None,
            scene,
            prepared,
            publisher,
            is_pristine: true,
            active_slot: String::new(),
            slots: HashMap::new(),
        }
    }
}
