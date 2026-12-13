use crate::model::{
    DeformedMesh, Exchange, FrameView, GeometryGroup, GeometryView, SkCore, SkError,
};
use crate::util::{decode_floats, encode_floats, push_le_f32s, push_le_u32s};
use parking_lot::Mutex;
use prost::Message as _;
use sk_api::session::model::Session;
use std::str::from_utf8;
use std::sync::Arc;
use std::time::Duration;

#[uniffi::export]
impl SkCore {
    #[uniffi::constructor]
    pub fn load_bytes(manifest_json: Vec<u8>, module_colors: bool) -> Result<Arc<Self>, SkError> {
        let json = from_utf8(&manifest_json).map_err(|error| SkError::InvalidJson {
            reason: error.to_string(),
        })?;
        let session = Session::load(json).map_err(|error| SkError::InvalidJson {
            reason: error.to_string(),
        })?;
        let exchange = Exchange {
            session,
            message: Vec::new(),
            geometry: Vec::new(),
        };
        Ok(Arc::new(Self {
            exchange: Mutex::new(exchange),
            module_colors,
        }))
    }

    pub fn description(&self) -> Vec<u8> {
        self.exchange
            .lock()
            .session
            .build_description()
            .encode_to_vec()
    }

    pub fn command(&self, command: Vec<u8>) -> Result<(), SkError> {
        self.exchange
            .lock()
            .session
            .apply_encoded(&command)
            .map_err(|error| SkError::Command {
                reason: error.to_string(),
            })
    }

    pub fn tick(&self, dt_seconds: f32) -> FrameView {
        let dt = Duration::try_from_secs_f32(dt_seconds).unwrap_or(Duration::ZERO);
        let mut exchange = self.exchange.lock();
        exchange.session.tick(dt);
        exchange.publish(self.module_colors)
    }

    pub fn frame(&self) -> FrameView {
        self.exchange.lock().publish(self.module_colors)
    }

    pub fn deform_mesh(
        &self,
        node_uid: String,
        positions: Vec<u8>,
        normals: Vec<u8>,
    ) -> DeformedMesh {
        let mut points = decode_floats(&positions);
        let mut directions = decode_floats(&normals);
        let stack = self
            .exchange
            .lock()
            .session
            .scene()
            .build_deform_stack(&node_uid);
        stack.apply(&mut points, &mut directions);
        DeformedMesh {
            positions: encode_floats(points),
            normals: encode_floats(directions),
        }
    }

    pub fn lsystem_geometry(&self, id: String) -> Option<GeometryView> {
        let mut exchange = self.exchange.lock();
        let Exchange {
            session,
            geometry: out,
            ..
        } = &mut *exchange;
        let system = session.scene().find_lsystem(&id)?;
        let geometry = system.geometry();
        out.clear();
        let positions = push_le_f32s(out, &geometry.positions);
        let normals = push_le_f32s(out, &geometry.normals);
        let uvs = push_le_f32s(out, &geometry.uvs);
        let flow = push_le_f32s(out, &geometry.flow);
        let indices = push_le_u32s(out, &geometry.indices);
        let groups = geometry
            .groups
            .iter()
            .map(|group| GeometryGroup {
                material: group.material.clone(),
                index_start: group.start,
                index_count: group.count,
            })
            .collect();
        Some(GeometryView {
            epoch: system.epoch(),
            lines: geometry.lines,
            address: out.as_ptr().expose_provenance() as u64,
            length: out.len() as u32,
            positions,
            normals,
            uvs,
            flow,
            indices,
            groups,
        })
    }
}
