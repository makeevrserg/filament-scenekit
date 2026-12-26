use crate::model::{
    DeformRestPart, DeformedMesh, DeformedMeshView, Exchange, FrameView, GeometryGroup,
    GeometryView, SkCore, SkError,
};
use crate::util::{
    decode_floats, decode_u32s, encode_floats, push_le_f32s, push_le_i16s, push_le_u32s,
};
use parking_lot::Mutex;
use prost::Message as _;
use sk_api::session::model::{PreparedSession, Session};
use sk_core::math::util::compute_mesh_quats;
use std::collections::HashMap;
use std::str::from_utf8;
use std::sync::Arc;
use std::time::Duration;

fn build_exchange(prepared: PreparedSession, session: Option<Session>) -> Exchange {
    Exchange {
        prepared,
        session,
        message: Vec::new(),
        geometry: Vec::new(),
        deform_rest: HashMap::new(),
        deform_points: Vec::new(),
        deform_normals: Vec::new(),
        deformed: Vec::new(),
    }
}

#[uniffi::export]
impl SkCore {
    #[uniffi::constructor]
    pub fn load_bytes(manifest_json: Vec<u8>, module_colors: bool) -> Result<Arc<Self>, SkError> {
        let json = from_utf8(&manifest_json).map_err(|error| SkError::InvalidJson {
            reason: error.to_string(),
        })?;
        let prepared = PreparedSession::load(json, &[]).map_err(|error| SkError::InvalidJson {
            reason: error.to_string(),
        })?;
        let session = prepared.start(&[]);
        Ok(Arc::new(Self {
            exchange: Mutex::new(build_exchange(prepared, Some(session))),
            module_colors,
        }))
    }

    #[uniffi::constructor]
    pub fn load_prepared(
        manifest_json: Vec<u8>,
        timelines_blob: Vec<u8>,
        curl_blobs: Vec<Vec<u8>>,
        module_colors: bool,
    ) -> Result<Arc<Self>, SkError> {
        let json = from_utf8(&manifest_json).map_err(|error| SkError::InvalidJson {
            reason: error.to_string(),
        })?;
        let timelines = (!timelines_blob.is_empty()).then_some(timelines_blob.as_slice());
        let slices: Vec<&[u8]> = curl_blobs.iter().map(Vec::as_slice).collect();
        let prepared = PreparedSession::load_with_timelines(json, timelines, &slices).map_err(
            |error| SkError::InvalidJson {
                reason: error.to_string(),
            },
        )?;
        Ok(Arc::new(Self {
            exchange: Mutex::new(build_exchange(prepared, None)),
            module_colors,
        }))
    }

    pub fn start(
        &self,
        motion_datablocks: Vec<u32>,
        curl_blobs: Vec<Vec<u8>>,
    ) -> Result<(), SkError> {
        let mut exchange = self.exchange.lock();
        if let Some(session) = exchange.session.as_mut() {
            if !curl_blobs.is_empty() {
                return Err(SkError::Command {
                    reason: "cannot attach curl blobs after start".to_string(),
                });
            }
            session.update_motion(&motion_datablocks);
            return Ok(());
        }
        let slices: Vec<&[u8]> = curl_blobs.iter().map(Vec::as_slice).collect();
        exchange
            .prepared
            .add_curl_blobs(&slices)
            .map_err(|error| SkError::Command {
                reason: error.to_string(),
            })?;
        let started = exchange.prepared.start(&motion_datablocks);
        exchange.session = Some(started);
        Ok(())
    }

    pub fn description(&self) -> Vec<u8> {
        self.exchange
            .lock()
            .prepared
            .build_description()
            .encode_to_vec()
    }

    pub fn command(&self, command: Vec<u8>) -> Result<(), SkError> {
        self.exchange
            .lock()
            .ensure_running()
            .apply_encoded(&command)
            .map_err(|error| SkError::Command {
                reason: error.to_string(),
            })
    }

    pub fn commands(&self, commands: Vec<Vec<u8>>) -> Result<(), SkError> {
        let mut exchange = self.exchange.lock();
        let session = exchange.ensure_running();
        for command in commands {
            session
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
        exchange.ensure_running().tick(dt);
        exchange.publish(self.module_colors)
    }

    pub fn frame(&self) -> FrameView {
        self.exchange.lock().publish(self.module_colors)
    }

    pub fn select_slot(&self, slot_id: String) -> bool {
        self.exchange.lock().ensure_running().select_slot(&slot_id)
    }

    pub fn drop_slot(&self, slot_id: String) -> bool {
        self.exchange.lock().ensure_running().drop_slot(&slot_id)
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
            prepared,
            session,
            deform_rest,
            deform_points,
            deform_normals,
            deformed,
            ..
        } = &mut *exchange;
        let running = session.get_or_insert_with(|| prepared.start(&[]));
        let rest = deform_rest.get(&node_uid)?.get(&part_index)?;
        deform_points.clear();
        deform_points.extend_from_slice(&rest.positions);
        deform_normals.clear();
        deform_normals.extend_from_slice(&rest.normals);
        let stack = running.scene().build_deform_stack(&node_uid);
        stack.apply(deform_points, deform_normals);
        let normal_slice = (!deform_normals.is_empty()).then_some(deform_normals.as_slice());
        let uv_slice = (!rest.uvs.is_empty()).then_some(rest.uvs.as_slice());
        let quats = compute_mesh_quats(deform_points, normal_slice, uv_slice, None, &rest.indices);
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
            .ensure_running()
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
            prepared,
            session,
            geometry: out,
            ..
        } = &mut *exchange;
        let running = session.get_or_insert_with(|| prepared.start(&[]));
        let system = running.scene().find_lsystem(&id)?;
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
