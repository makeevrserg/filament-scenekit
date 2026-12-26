use sk_api::session::model::{PreparedSession, Session};
use std::collections::HashMap;

pub(crate) struct DeformRestPart {
    pub(crate) positions: Vec<f32>,
    pub(crate) normals: Vec<f32>,
    pub(crate) uvs: Vec<f32>,
    pub(crate) indices: Vec<u32>,
}

pub(crate) struct Exchange {
    pub(crate) prepared: PreparedSession,
    pub(crate) session: Option<Session>,
    pub(crate) message: Vec<u8>,
    pub(crate) geometry: Vec<u8>,
    pub(crate) deform_rest: HashMap<String, HashMap<u32, DeformRestPart>>,
    pub(crate) deform_points: Vec<f32>,
    pub(crate) deform_normals: Vec<f32>,
    pub(crate) deformed: Vec<u8>,
}
