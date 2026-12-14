use crate::math::util::{pack_orthonormal_frame, pack_orthonormal_frame_signed};
use crate::procedural::model::MeshBuffers;
use crate::procedural::util::resolve_plane_basis;
use std::f32::consts::PI;
use std::ops::Mul as _;

pub fn build_sphere_mesh(
    radius: f32,
    longitude_segments: u32,
    latitude_segments: u32,
) -> MeshBuffers {
    let lon = longitude_segments.max(3);
    let lat = latitude_segments.max(2);
    let capacity = ((lon + 1) * (lat + 1)) as usize;
    let mut mesh = MeshBuffers {
        positions: Vec::with_capacity(capacity * 3),
        normals: Vec::with_capacity(capacity * 3),
        tangents: Vec::with_capacity(capacity * 4),
        uvs: Vec::with_capacity(capacity * 2),
        indices: Vec::with_capacity((lon * lat * 6) as usize),
    };
    for lat_index in 0..=lat {
        let v = lat_index as f32 / lat as f32;
        let (sin_theta, cos_theta) = PI.mul(v).sin_cos();
        for lon_index in 0..=lon {
            let u = lon_index as f32 / lon as f32;
            let phi = 2.0 * PI * u;
            let (sin_phi, cos_phi) = phi.sin_cos();
            let normal = [sin_theta * cos_phi, cos_theta, sin_theta * sin_phi];
            let tangent = [-sin_phi, 0.0, cos_phi];
            mesh.positions
                .extend(normal.map(|component| component * radius));
            mesh.normals.extend(normal);
            mesh.tangents.extend(pack_orthonormal_frame(tangent, normal));
            mesh.uvs.extend([u, v]);
        }
    }
    let stride = lon + 1;
    for lat_index in 0..lat {
        for lon_index in 0..lon {
            let first = lat_index * stride + lon_index;
            let second = first + stride;
            let third = first + 1;
            let fourth = second + 1;
            mesh.indices
                .extend([first, third, second, third, fourth, second]);
        }
    }
    mesh
}

pub fn build_plane_mesh(size: [f32; 2], segments: [u32; 2], orientation: &str) -> MeshBuffers {
    let basis = resolve_plane_basis(orientation);
    let nx = segments[0].max(1);
    let ny = segments[1].max(1);
    let capacity = ((nx + 1) * (ny + 1)) as usize;
    let packed_tangent = pack_orthonormal_frame_signed(basis.u_axis, basis.normal, -1.0);
    let mut mesh = MeshBuffers {
        positions: Vec::with_capacity(capacity * 3),
        normals: Vec::with_capacity(capacity * 3),
        tangents: Vec::with_capacity(capacity * 4),
        uvs: Vec::with_capacity(capacity * 2),
        indices: Vec::with_capacity((nx * ny * 6) as usize),
    };
    for iy in 0..=ny {
        let t = iy as f32 / ny as f32;
        for ix in 0..=nx {
            let s = ix as f32 / nx as f32;
            let u_offset = (s - 0.5) * size[0];
            let v_offset = (t - 0.5) * size[1];
            for axis in 0..3 {
                mesh.positions
                    .push(basis.u_axis[axis] * u_offset + basis.v_axis[axis] * v_offset);
            }
            mesh.normals.extend(basis.normal);
            mesh.tangents.extend(packed_tangent);
            mesh.uvs.extend([s, 1.0 - t]);
        }
    }
    let stride = nx + 1;
    for iy in 0..ny {
        for ix in 0..nx {
            let first = iy * stride + ix;
            let second = first + 1;
            let third = first + stride;
            let fourth = third + 1;
            mesh.indices
                .extend([first, second, third, second, fourth, third]);
        }
    }
    mesh
}
