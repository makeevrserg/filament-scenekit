use crate::model::{MeshData, SkError};
use crate::util::build_mesh_data;
use sk_core::bundle::util::decompress_zstd as decode_zstd_stream;
use sk_core::procedural::util::{build_plane_mesh, build_sphere_mesh};

uniffi::setup_scaffolding!();

pub mod model {
    pub use byte_range::ByteRange;
    pub use deformed_mesh::DeformedMesh;
    pub use deformed_mesh_view::DeformedMeshView;
    pub(crate) use exchange::{DeformRestPart, Exchange};
    pub use frame_view::FrameView;
    pub use geometry_group::GeometryGroup;
    pub use geometry_view::GeometryView;
    pub use mesh_data::MeshData;
    pub use sk_core::SkCore;
    pub use sk_error::SkError;
    mod byte_range;
    mod deformed_mesh;
    mod deformed_mesh_view;
    mod exchange;
    mod frame_view;
    mod geometry_group;
    mod geometry_view;
    mod mesh_data;
    mod sk_core;
    mod sk_error;
}

pub(crate) mod util {
    pub(crate) use byte_pack::{
        decode_floats, decode_u32s, encode_floats, push_le_f32s, push_le_i16s, push_le_u32s,
    };
    pub(crate) use mesh_convert::build_mesh_data;
    mod byte_pack;
    mod exchange_ext;
    mod mesh_convert;
    mod sk_core_ext;
}

#[uniffi::export]
pub fn sphere_mesh(
    radius: f32,
    longitude_segments: u32,
    latitude_segments: u32,
    flip_v: bool,
) -> MeshData {
    let mesh = build_sphere_mesh(radius, longitude_segments, latitude_segments);
    build_mesh_data(mesh, flip_v)
}

#[uniffi::export]
pub fn plane_mesh(
    width: f32,
    depth: f32,
    segments_x: u32,
    segments_y: u32,
    orientation: String,
    flip_v: bool,
) -> MeshData {
    let mesh = build_plane_mesh([width, depth], [segments_x, segments_y], &orientation);
    build_mesh_data(mesh, flip_v)
}

#[uniffi::export]
pub fn decompress_zstd(compressed: Vec<u8>, expected_size: u32) -> Result<Vec<u8>, SkError> {
    decode_zstd_stream(&compressed, expected_size as usize).map_err(|error| SkError::Bundle {
        reason: error.to_string(),
    })
}
