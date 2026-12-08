use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use prost::Message;
use sk_api::Session;
use sk_core::procedural;

uniffi::setup_scaffolding!();

#[derive(Debug, uniffi::Error)]
pub enum SkError {
    InvalidJson { reason: String },
    Command { reason: String },
}

impl fmt::Display for SkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkError::InvalidJson { reason } => write!(f, "invalid scene json: {reason}"),
            SkError::Command { reason } => write!(f, "command: {reason}"),
        }
    }
}

impl std::error::Error for SkError {}

#[derive(uniffi::Record)]
pub struct DeformedMesh {
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
}

#[derive(uniffi::Record)]
pub struct MeshData {
    pub positions: Vec<u8>,
    pub normals: Vec<u8>,
    pub uvs: Vec<u8>,
    pub indices: Vec<u8>,
}

#[derive(uniffi::Record)]
pub struct GeometryGroup {
    pub material: Option<String>,
    pub index_start: u32,
    pub index_count: u32,
}

#[derive(uniffi::Record)]
pub struct ByteRange {
    pub offset: u32,
    pub length: u32,
}

#[derive(uniffi::Record)]
pub struct GeometryView {
    pub epoch: u64,
    pub lines: bool,
    pub address: u64,
    pub length: u32,
    pub positions: ByteRange,
    pub normals: ByteRange,
    pub uvs: ByteRange,
    pub flow: ByteRange,
    pub indices: ByteRange,
    pub groups: Vec<GeometryGroup>,
}

#[derive(uniffi::Record)]
pub struct FrameView {
    pub message_address: u64,
    pub message_length: u32,
    pub data_address: u64,
    pub data_length: u32,
}

struct Exchange {
    session: Session,
    message: Vec<u8>,
    data: Vec<u8>,
    geometry: Vec<u8>,
}

impl Exchange {
    fn publish(&mut self, module_colors: bool) -> FrameView {
        let frame = self.session.frame(module_colors, &mut self.data);
        self.message.clear();
        frame.encode_raw(&mut self.message);
        FrameView {
            message_address: self.message.as_ptr().expose_provenance() as u64,
            message_length: self.message.len() as u32,
            data_address: self.data.as_ptr().expose_provenance() as u64,
            data_length: self.data.len() as u32,
        }
    }
}

#[derive(uniffi::Object)]
pub struct SkCore {
    exchange: Mutex<Exchange>,
    module_colors: bool,
}

impl SkCore {
    fn exchange(&self) -> MutexGuard<'_, Exchange> {
        self.exchange.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[uniffi::export]
impl SkCore {
    #[uniffi::constructor]
    pub fn load(manifest_json: String, module_colors: bool) -> Result<Arc<Self>, SkError> {
        let session = Session::load(manifest_json).map_err(|error| SkError::InvalidJson { reason: error.to_string() })?;
        Ok(Arc::new(Self { exchange: Mutex::new(Exchange { session, message: Vec::new(), data: Vec::new(), geometry: Vec::new() }), module_colors }))
    }

    pub fn command(&self, command: Vec<u8>) -> Result<(), SkError> {
        self.exchange().session.apply_encoded(&command).map_err(|reason| SkError::Command { reason })
    }

    pub fn tick(&self, dt_seconds: f32) -> FrameView {
        let mut exchange = self.exchange();
        exchange.session.tick(dt_seconds);
        exchange.publish(self.module_colors)
    }

    pub fn frame(&self) -> FrameView {
        self.exchange().publish(self.module_colors)
    }

    pub fn deform_mesh(&self, node_uid: String, positions: Vec<u8>, normals: Vec<u8>) -> DeformedMesh {
        let mut points = bytes_to_floats(&positions);
        let mut directions = bytes_to_floats(&normals);
        self.exchange().session.scene().deform_mesh(&node_uid, &mut points, &mut directions);
        DeformedMesh { positions: floats_to_bytes(points), normals: floats_to_bytes(directions) }
    }

    pub fn lsystem_geometry(&self, id: String) -> Option<GeometryView> {
        let mut exchange = self.exchange();
        let Exchange { session, geometry: out, .. } = &mut *exchange;
        let system = session.scene().lsystem(&id)?;
        let g = system.geometry();
        out.clear();
        let positions = push_le(out, g.positions.iter().map(|v| v.to_le_bytes()));
        let normals = push_le(out, g.normals.iter().map(|v| v.to_le_bytes()));
        let uvs = push_le(out, g.uvs.iter().map(|v| v.to_le_bytes()));
        let flow = push_le(out, g.flow.iter().map(|v| v.to_le_bytes()));
        let indices = push_le(out, g.indices.iter().map(|i| i.to_le_bytes()));
        Some(GeometryView {
            epoch: system.epoch(),
            lines: g.lines,
            address: out.as_ptr().expose_provenance() as u64,
            length: out.len() as u32,
            positions,
            normals,
            uvs,
            flow,
            indices,
            groups: g
                .groups
                .iter()
                .map(|gr| GeometryGroup { material: gr.material.clone(), index_start: gr.start, index_count: gr.count })
                .collect(),
        })
    }
}

#[uniffi::export]
pub fn sphere_mesh(radius: f32, longitude_segments: u32, latitude_segments: u32) -> MeshData {
    mesh_data(procedural::sphere(radius, longitude_segments, latitude_segments))
}

#[uniffi::export]
pub fn plane_mesh(width: f32, depth: f32, segments_x: u32, segments_y: u32, orientation: String) -> MeshData {
    mesh_data(procedural::plane([width, depth], [segments_x, segments_y], &orientation))
}

fn mesh_data(mesh: procedural::MeshBuffers) -> MeshData {
    MeshData {
        positions: floats_to_bytes(mesh.positions),
        normals: floats_to_bytes(mesh.normals),
        uvs: floats_to_bytes(mesh.uvs),
        indices: mesh.indices.iter().flat_map(|i| i.to_le_bytes()).collect(),
    }
}

fn push_le(out: &mut Vec<u8>, values: impl ExactSizeIterator<Item = [u8; 4]>) -> ByteRange {
    let start = out.len();
    out.reserve(values.len() * 4);
    for bytes in values {
        out.extend_from_slice(&bytes);
    }
    ByteRange { offset: start as u32, length: (out.len() - start) as u32 }
}

fn floats_to_bytes(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}

fn bytes_to_floats(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}
