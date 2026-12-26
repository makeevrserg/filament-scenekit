use crate::math::model::Vec3;
use crate::math::util::{add, cross, dot, mul, normalize, sub};
use std::ops::Add as _;

const SNORM16_MAX: f32 = 32767.0;
const QUAT_W_BIAS: f32 = 1.0 / SNORM16_MAX;

fn pack_snorm16(value: f32) -> i16 {
    (value.clamp(-1.0, 1.0) * SNORM16_MAX).round() as i16
}

fn build_basis_quat(t: Vec3, b: Vec3, n: Vec3) -> [f32; 4] {
    let trace = t[0] + b[1] + n[2];
    if trace > 0.0 {
        let s = trace.add(1.0).sqrt() * 2.0;
        [
            (b[2] - n[1]) / s,
            (n[0] - t[2]) / s,
            (t[1] - b[0]) / s,
            0.25 * s,
        ]
    } else if t[0] > b[1] && t[0] > n[2] {
        let s = (1.0 + t[0] - b[1] - n[2]).sqrt() * 2.0;
        [
            0.25 * s,
            (b[0] + t[1]) / s,
            (n[0] + t[2]) / s,
            (b[2] - n[1]) / s,
        ]
    } else if b[1] > n[2] {
        let s = (1.0 + b[1] - t[0] - n[2]).sqrt() * 2.0;
        [
            (b[0] + t[1]) / s,
            0.25 * s,
            (n[1] + b[2]) / s,
            (n[0] - t[2]) / s,
        ]
    } else {
        let s = (1.0 + n[2] - t[0] - b[1]).sqrt() * 2.0;
        [
            (n[0] + t[2]) / s,
            (n[1] + b[2]) / s,
            0.25 * s,
            (t[1] - b[0]) / s,
        ]
    }
}

pub fn resolve_ortho_tangent(tangent_hint: Vec3, n: Vec3) -> Vec3 {
    let projected = sub(tangent_hint, mul(n, dot(n, tangent_hint)));
    normalize(projected).unwrap_or_else(|| {
        let fallback = if n[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        normalize(cross(fallback, n)).unwrap_or([1.0, 0.0, 0.0])
    })
}

pub fn pack_orthonormal_frame_signed(t: Vec3, n: Vec3, sign: f32) -> [i16; 4] {
    let [mut qx, mut qy, mut qz, mut qw] = build_basis_quat(t, cross(n, t), n);
    let len = (qx * qx + qy * qy + qz * qz + qw * qw).sqrt();
    if len > 1e-12 {
        let inv = 1.0 / len;
        qx *= inv;
        qy *= inv;
        qz *= inv;
        qw *= inv;
    } else {
        (qx, qy, qz, qw) = (0.0, 0.0, 0.0, 1.0);
    }
    if qw < 0.0 {
        (qx, qy, qz, qw) = (-qx, -qy, -qz, -qw);
    }
    if qw < QUAT_W_BIAS {
        let factor = (1.0 - QUAT_W_BIAS * QUAT_W_BIAS).sqrt();
        (qx, qy, qz, qw) = (qx * factor, qy * factor, qz * factor, QUAT_W_BIAS);
    }
    if sign < 0.0 {
        (qx, qy, qz, qw) = (-qx, -qy, -qz, -qw);
    }
    [
        pack_snorm16(qx),
        pack_snorm16(qy),
        pack_snorm16(qz),
        pack_snorm16(qw),
    ]
}

pub fn pack_orthonormal_frame(t: Vec3, n: Vec3) -> [i16; 4] {
    pack_orthonormal_frame_signed(t, n, 1.0)
}

fn read_vec3(slice: &[f32], vertex: usize) -> Vec3 {
    let base = vertex * 3;
    [slice[base], slice[base + 1], slice[base + 2]]
}

fn compute_vertex_normals(positions: &[f32], indices: &[u32], count: usize) -> Vec<Vec3> {
    let mut accum = vec![[0.0_f32; 3]; count];
    let (triangles, _) = indices.as_chunks::<3>();
    for tri in triangles {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        if i0 >= count || i1 >= count || i2 >= count {
            continue;
        }
        let p0 = read_vec3(positions, i0);
        let p1 = read_vec3(positions, i1);
        let p2 = read_vec3(positions, i2);
        let face = cross(sub(p1, p0), sub(p2, p0));
        accum[i0] = add(accum[i0], face);
        accum[i1] = add(accum[i1], face);
        accum[i2] = add(accum[i2], face);
    }
    accum
        .into_iter()
        .map(|n| normalize(n).unwrap_or([0.0, 1.0, 0.0]))
        .collect()
}

fn accumulate_uv_tangents(
    positions: &[f32],
    uvs: &[f32],
    indices: &[u32],
    tan: &mut [Vec3],
    bitan: &mut [Vec3],
) {
    let count = tan.len();
    let (triangles, _) = indices.as_chunks::<3>();
    for tri in triangles {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        if i0 >= count || i1 >= count || i2 >= count {
            continue;
        }
        let p0 = read_vec3(positions, i0);
        let p1 = read_vec3(positions, i1);
        let p2 = read_vec3(positions, i2);
        let e1 = sub(p1, p0);
        let e2 = sub(p2, p0);
        let du1 = uvs[i1 * 2] - uvs[i0 * 2];
        let dv1 = uvs[i1 * 2 + 1] - uvs[i0 * 2 + 1];
        let du2 = uvs[i2 * 2] - uvs[i0 * 2];
        let dv2 = uvs[i2 * 2 + 1] - uvs[i0 * 2 + 1];
        let det = du1 * dv2 - du2 * dv1;
        if det.abs() <= 1e-12 {
            continue;
        }
        let inv = 1.0 / det;
        let t = mul(sub(mul(e1, dv2), mul(e2, dv1)), inv);
        let b = mul(sub(mul(e2, du1), mul(e1, du2)), inv);
        for index in [i0, i1, i2] {
            tan[index] = add(tan[index], t);
            bitan[index] = add(bitan[index], b);
        }
    }
}

pub fn compute_mesh_quats(
    positions: &[f32],
    normals: Option<&[f32]>,
    uvs: Option<&[f32]>,
    tangents: Option<&[f32]>,
    indices: &[u32],
) -> Vec<i16> {
    let count = positions.len() / 3;
    let mut out = Vec::with_capacity(count * 4);
    if count == 0 {
        return out;
    }
    let resolved_normals: Vec<Vec3> = match normals {
        Some(values) if values.len() >= count * 3 => (0..count)
            .map(|vertex| normalize(read_vec3(values, vertex)).unwrap_or([0.0, 1.0, 0.0]))
            .collect(),
        _ => compute_vertex_normals(positions, indices, count),
    };
    if let Some(tan_values) = tangents.filter(|values| values.len() >= count * 4) {
        for (vertex, &n) in resolved_normals.iter().enumerate() {
            let base = vertex * 4;
            let hint = [tan_values[base], tan_values[base + 1], tan_values[base + 2]];
            let sign = if tan_values[base + 3] < 0.0 {
                -1.0
            } else {
                1.0
            };
            let t = resolve_ortho_tangent(hint, n);
            out.extend(pack_orthonormal_frame_signed(t, n, sign));
        }
        return out;
    }
    if let Some(uv_values) = uvs.filter(|values| values.len() >= count * 2) {
        let mut tan = vec![[0.0_f32; 3]; count];
        let mut bitan = vec![[0.0_f32; 3]; count];
        accumulate_uv_tangents(positions, uv_values, indices, &mut tan, &mut bitan);
        for (vertex, &n) in resolved_normals.iter().enumerate() {
            let t = resolve_ortho_tangent(tan[vertex], n);
            let sign = if dot(cross(n, t), bitan[vertex]) < 0.0 {
                -1.0
            } else {
                1.0
            };
            out.extend(pack_orthonormal_frame_signed(t, n, sign));
        }
        return out;
    }
    for &n in &resolved_normals {
        let t = resolve_ortho_tangent([0.0; 3], n);
        out.extend(pack_orthonormal_frame(t, n));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::compute_mesh_quats;

    #[test]
    fn cube_quats_are_unit_with_non_negative_w() {
        let positions: Vec<f32> = [
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ]
        .concat();
        let indices: Vec<u32> = vec![
            0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6, 1, 2, 6, 1, 6,
            5, 0, 4, 7, 0, 7, 3,
        ];
        let quats = compute_mesh_quats(&positions, None, None, None, &indices);
        assert_eq!(quats.len(), 8 * 4);
        let (quat_chunks, _) = quats.as_chunks::<4>();
        for quat in quat_chunks {
            let len = quat
                .iter()
                .map(|&value| (value as f32 / 32767.0).powi(2))
                .sum::<f32>()
                .sqrt();
            assert!((len - 1.0).abs() < 1e-3, "len {len}");
            assert!(quat[3] >= 0);
        }
    }
}
