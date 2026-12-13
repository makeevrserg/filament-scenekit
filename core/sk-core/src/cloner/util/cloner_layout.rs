use crate::cloner::model::RadialPoint;
use crate::manifest::model::{Distribution, Plane, Radial};
use crate::math::model::{Quat, Transform, Vec3};
use crate::math::util::build_quat_from_axis_angle;
use std::ops::Sub as _;

const UNIT_SCALE: Vec3 = [1.0; 3];

fn compute_axis_offset(index: u32, count: u32, size: f32) -> f32 {
    if count <= 1 {
        return 0.0;
    }
    index as f32 * size / (count - 1) as f32 - size / 2.0
}

fn resolve_radial_point(plane: Plane, radius: f32, sin_angle: f32, cos_angle: f32) -> RadialPoint {
    match plane {
        Plane::Xy => RadialPoint {
            position: [radius * cos_angle, radius * sin_angle, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        Plane::Xz => RadialPoint {
            position: [radius * cos_angle, 0.0, -radius * sin_angle],
            normal: [0.0, 1.0, 0.0],
        },
        Plane::Zy => RadialPoint {
            position: [0.0, radius * sin_angle, radius * cos_angle],
            normal: [1.0, 0.0, 0.0],
        },
    }
}

fn build_radial_transform(radial: &Radial, step: f32, index: u32) -> Transform {
    let angle_deg = radial.start + step * index as f32;
    let angle = angle_deg.to_radians();
    let (sin_angle, cos_angle) = angle.sin_cos();
    let point = resolve_radial_point(radial.plane, radial.radius, sin_angle, cos_angle);
    let rotation = if radial.align {
        build_quat_from_axis_angle(point.normal, angle)
    } else {
        Quat::IDENTITY
    };
    Transform {
        position: point.position,
        rotation,
        scale: UNIT_SCALE,
    }
}

pub(crate) fn write_layout(distribution: &Distribution, out: &mut Vec<Transform>) {
    match distribution {
        Distribution::Grid(grid) => {
            let [cx, cy, cz] = grid.count;
            out.reserve((cx * cy * cz) as usize);
            for z in 0..cz {
                for y in 0..cy {
                    for x in 0..cx {
                        let position = [
                            compute_axis_offset(x, cx, grid.size[0]),
                            compute_axis_offset(y, cy, grid.size[1]),
                            compute_axis_offset(z, cz, grid.size[2]),
                        ];
                        out.push(Transform {
                            position,
                            rotation: Quat::IDENTITY,
                            scale: UNIT_SCALE,
                        });
                    }
                }
            }
        }
        Distribution::Radial(radial) => {
            let span = radial.end - radial.start;
            let divisions = if span.abs().sub(360.0).abs() < 1e-4 {
                radial.count
            } else {
                radial.count.saturating_sub(1)
            };
            let step = if divisions == 0 {
                0.0
            } else {
                span / divisions as f32
            };
            out.extend((0..radial.count).map(|index| build_radial_transform(radial, step, index)));
        }
        Distribution::Modules(_) | Distribution::Unsupported => {}
    }
}
