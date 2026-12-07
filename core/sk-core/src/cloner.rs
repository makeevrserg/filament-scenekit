use crate::manifest::{ClonerDef, Distribution, Plane, Select};
use crate::math::{Quat, Vec3};
use crate::noise::hash01;

pub(crate) fn layout(distribution: &Distribution) -> Vec<(Vec3, Quat)> {
    match distribution {
        Distribution::Grid(grid) => {
            let [cx, cy, cz] = grid.count;
            let mut out = Vec::with_capacity((cx * cy * cz) as usize);
            for z in 0..cz {
                for y in 0..cy {
                    for x in 0..cx {
                        let p = [axis(x, cx, grid.size[0]), axis(y, cy, grid.size[1]), axis(z, cz, grid.size[2])];
                        out.push((p, Quat::IDENTITY));
                    }
                }
            }
            out
        }
        Distribution::Radial(radial) => {
            let span = radial.end - radial.start;
            let divisions = if (span.abs() - 360.0).abs() < 1e-4 { radial.count } else { radial.count.saturating_sub(1) };
            let step = if divisions == 0 { 0.0 } else { span / divisions as f32 };
            (0..radial.count)
                .map(|i| {
                    let angle = (radial.start + step * i as f32).to_radians();
                    let (s, c) = angle.sin_cos();
                    let r = radial.radius;
                    let (position, normal) = match radial.plane {
                        Plane::Xy => ([r * c, r * s, 0.0], [0.0, 0.0, 1.0]),
                        Plane::Xz => ([r * c, 0.0, -r * s], [0.0, 1.0, 0.0]),
                        Plane::Zy => ([0.0, r * s, r * c], [1.0, 0.0, 0.0]),
                    };
                    let rotation = if radial.align { Quat::from_axis_angle(normal, angle) } else { Quat::IDENTITY };
                    (position, rotation)
                })
                .collect()
        }
        Distribution::Modules(_) | Distribution::Unsupported => Vec::new(),
    }
}

pub(crate) fn select(def: &ClonerDef, count: usize) -> Vec<usize> {
    let slots = def.sources.len().max(1);
    (0..count)
        .map(|i| match def.select {
            Select::Random => ((hash01(def.seed, i as u64, 0x5e1ec7) * slots as f32) as usize).min(slots - 1),
            Select::Iterate | Select::Unsupported => i % slots,
        })
        .collect()
}

fn axis(index: u32, count: u32, size: f32) -> f32 {
    if count <= 1 {
        return 0.0;
    }
    index as f32 * size / (count - 1) as f32 - size / 2.0
}
