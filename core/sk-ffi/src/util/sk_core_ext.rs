use crate::model::{
    DeformRestPart, DeformedMesh, DeformedMeshView, Exchange, FrameView, GeometryGroup,
    GeometryView, SkCore, SkError,
};
use crate::util::{
    decode_floats, decode_u32s, encode_floats, push_le_f32s, push_le_i16s, push_le_u32s,
};
use parking_lot::Mutex;
use prost::Message as _;
use sk_api::session::model::Session;
use sk_core::math::util::compute_mesh_quats;
use std::collections::HashMap;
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
            deform_rest: HashMap::new(),
            deform_points: Vec::new(),
            deform_normals: Vec::new(),
            deformed: Vec::new(),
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

    pub fn commands(&self, commands: Vec<Vec<u8>>) -> Result<(), SkError> {
        let mut exchange = self.exchange.lock();
        for command in commands {
            exchange
                .session
                .apply_encoded(&command)
                .map_err(|error| SkError::Command {
                    reason: error.to_string(),
                })?;
        }
        Ok(())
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

    pub fn register_deform_part(
        &self,
        node_uid: String,
        part_index: u32,
        positions: Vec<u8>,
        normals: Vec<u8>,
        uvs: Vec<u8>,
        indices: Vec<u8>,
    ) {
        let rest = DeformRestPart {
            positions: decode_floats(&positions),
            normals: decode_floats(&normals),
            uvs: decode_floats(&uvs),
            indices: decode_u32s(&indices),
        };
        self.exchange
            .lock()
            .deform_rest
            .entry(node_uid)
            .or_default()
            .insert(part_index, rest);
    }

    pub fn deform_cached_part(
        &self,
        node_uid: String,
        part_index: u32,
    ) -> Option<DeformedMeshView> {
        let mut exchange = self.exchange.lock();
        let Exchange {
            session,
            deform_rest,
            deform_points,
            deform_normals,
            deformed,
            ..
        } = &mut *exchange;
        let rest = deform_rest.get(&node_uid)?.get(&part_index)?;
        deform_points.clear();
        deform_points.extend_from_slice(&rest.positions);
        deform_normals.clear();
        deform_normals.extend_from_slice(&rest.normals);
        let stack = session.scene().build_deform_stack(&node_uid);
        stack.apply(deform_points, deform_normals);
        let normal_slice = (!deform_normals.is_empty()).then_some(deform_normals.as_slice());
        let uv_slice = (!rest.uvs.is_empty()).then_some(rest.uvs.as_slice());
        let quats = compute_mesh_quats(
            deform_points,
            normal_slice,
            uv_slice,
            None,
            &rest.indices,
        );
        deformed.clear();
        let positions = push_le_f32s(deformed, deform_points);
        let normals = push_le_f32s(deformed, deform_normals);
        let tangents = push_le_i16s(deformed, &quats);
        Some(DeformedMeshView {
            address: deformed.as_ptr().expose_provenance() as u64,
            length: deformed.len() as u32,
            positions,
            normals,
            tangents,
        })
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
        let tangents = push_le_i16s(out, &geometry.tangents);
        let uvs = push_le_f32s(out, &geometry.uvs);
        let flow = push_le_f32s(out, &geometry.flow);
        let indices = push_le_u32s(out, &geometry.indices);
        let bounds = if geometry.positions.is_empty() {
            Vec::new()
        } else {
            geometry.bounds.to_vec()
        };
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
            tangents,
            uvs,
            flow,
            indices,
            bounds,
            groups,
        })
    }
}
