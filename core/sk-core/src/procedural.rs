use std::f32::consts::PI;

#[derive(Debug, Clone, Default)]
pub struct MeshBuffers {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
}

pub fn sphere(radius: f32, longitude_segments: u32, latitude_segments: u32) -> MeshBuffers {
    let lon = longitude_segments.max(3);
    let lat = latitude_segments.max(2);
    let capacity = ((lon + 1) * (lat + 1)) as usize;
    let mut mesh = MeshBuffers {
        positions: Vec::with_capacity(capacity * 3),
        normals: Vec::with_capacity(capacity * 3),
        uvs: Vec::with_capacity(capacity * 2),
        indices: Vec::with_capacity((lon * lat * 6) as usize),
    };
    for i in 0..=lat {
        let v = i as f32 / lat as f32;
        let (sin_theta, cos_theta) = (PI * v).sin_cos();
        for j in 0..=lon {
            let u = j as f32 / lon as f32;
            let (sin_phi, cos_phi) = (2.0 * PI * u).sin_cos();
            let normal = [sin_theta * cos_phi, cos_theta, sin_theta * sin_phi];
            mesh.positions.extend(normal.map(|c| c * radius));
            mesh.normals.extend(normal);
            mesh.uvs.extend([u, v]);
        }
    }
    let stride = lon + 1;
    for i in 0..lat {
        for j in 0..lon {
            let a = i * stride + j;
            let b = a + stride;
            let c = a + 1;
            let d = b + 1;
            mesh.indices.extend([a, c, b, c, d, b]);
        }
    }
    mesh
}

pub fn plane(size: [f32; 2], segments: [u32; 2], orientation: &str) -> MeshBuffers {
    let (u_axis, v_axis, normal) = basis(orientation);
    let nx = segments[0].max(1);
    let ny = segments[1].max(1);
    let capacity = ((nx + 1) * (ny + 1)) as usize;
    let mut mesh = MeshBuffers {
        positions: Vec::with_capacity(capacity * 3),
        normals: Vec::with_capacity(capacity * 3),
        uvs: Vec::with_capacity(capacity * 2),
        indices: Vec::with_capacity((nx * ny * 6) as usize),
    };
    for iy in 0..=ny {
        let t = iy as f32 / ny as f32;
        for ix in 0..=nx {
            let s = ix as f32 / nx as f32;
            let (a, b) = ((s - 0.5) * size[0], (t - 0.5) * size[1]);
            for axis in 0..3 {
                mesh.positions.push(u_axis[axis] * a + v_axis[axis] * b);
            }
            mesh.normals.extend(normal);
            mesh.uvs.extend([s, 1.0 - t]);
        }
    }
    let stride = nx + 1;
    for iy in 0..ny {
        for ix in 0..nx {
            let a = iy * stride + ix;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

fn basis(orientation: &str) -> ([f32; 3], [f32; 3], [f32; 3]) {
    match orientation {
        "negY" => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
        "posX" => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        "negX" => ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
        "negZ" => ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        "posZ" => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        _ => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
    }
}
