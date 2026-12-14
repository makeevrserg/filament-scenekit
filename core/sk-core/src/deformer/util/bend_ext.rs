use crate::deformer::model::{Bend, BendBounds, BendEval, BendMode, BendOrigin, DeformerFrame};
use crate::math::model::Vec3;
use crate::math::util::normalize;

fn resolve_bend_bounds(origin: BendOrigin, length: f32) -> BendBounds {
    let half = length / 2.0;
    match origin {
        BendOrigin::Bottom => BendBounds {
            origin_y: -half,
            flip: 1.0,
            low: 0.0,
            high: length,
        },
        BendOrigin::Top => BendBounds {
            origin_y: half,
            flip: -1.0,
            low: 0.0,
            high: length,
        },
        BendOrigin::CenterC => BendBounds {
            origin_y: 0.0,
            flip: 1.0,
            low: -half,
            high: half,
        },
        BendOrigin::CenterS => BendBounds {
            origin_y: 0.0,
            flip: 1.0,
            low: 0.0,
            high: half,
        },
    }
}

fn bend_normal(bend: &Bend, frame: &DeformerFrame, eval: &BendEval, normal: &mut Vec3) {
    let length = bend.size[1];
    let local_normal = frame.transform_normal_to_local(*normal);
    let nx = eval.cos_angle * local_normal[0] - eval.sin_angle * local_normal[2];
    let nz = eval.sin_angle * local_normal[0] + eval.cos_angle * local_normal[2];
    let bounds = eval.bounds;
    let in_range = (bounds.low..=bounds.high).contains(&eval.height);
    let is_bent = bend.mode == BendMode::Unlimited || in_range;
    let stretch = if is_bent {
        (eval.radius - eval.xm) * eval.theta / length
    } else {
        1.0
    };
    let divisor = if stretch.abs() > 1e-9 { stretch } else { 1.0 };
    let ny = local_normal[1] * bounds.flip / divisor;
    let rx = nx * eval.cos_phi + ny * eval.sin_phi;
    let ry = (-nx * eval.sin_phi + ny * eval.cos_phi) * bounds.flip;
    let bent_local = [
        eval.cos_angle * rx + eval.sin_angle * nz,
        ry,
        -eval.sin_angle * rx + eval.cos_angle * nz,
    ];
    if let Some(normalized) = normalize(frame.transform_normal_to_parent(bent_local)) {
        *normal = normalized;
    }
}

struct PreparedBend {
    theta: f32,
    length: f32,
    half_length: f32,
    cos_angle: f32,
    sin_angle: f32,
    bounds: BendBounds,
    radius: f32,
}

impl Bend {
    fn prepare(&self) -> Option<PreparedBend> {
        let theta = self.strength.to_radians();
        let length = self.size[1];
        if theta.abs() < 1e-9 || length <= 0.0 {
            return None;
        }
        let angle_rad = self.angle.to_radians();
        let (sin_angle, cos_angle) = angle_rad.sin_cos();
        let bounds = resolve_bend_bounds(self.origin, length);
        let radius_offset = if self.keep_length {
            0.0
        } else {
            self.size[0] / 2.0
        };
        Some(PreparedBend {
            theta,
            length,
            half_length: length / 2.0,
            cos_angle,
            sin_angle,
            bounds,
            radius: length / theta + radius_offset,
        })
    }

    fn apply_prepared(
        &self,
        prepared: &PreparedBend,
        frame: &DeformerFrame,
        position: &mut Vec3,
        normal: Option<&mut Vec3>,
    ) {
        let local = frame.transform_point_to_local(*position);
        let in_box = (-prepared.half_length..=prepared.half_length).contains(&local[1]);
        if self.mode == BendMode::WithinBox && !in_box {
            return;
        }
        let xb = prepared.cos_angle * local[0] - prepared.sin_angle * local[2];
        let zb = prepared.sin_angle * local[0] + prepared.cos_angle * local[2];
        let mirror = if self.origin == BendOrigin::CenterS && local[1] < 0.0 {
            -1.0
        } else {
            1.0
        };
        let bounds = prepared.bounds;
        let height = (local[1] - bounds.origin_y) * bounds.flip * mirror;
        let xm = xb * mirror;
        let clamped_height = if self.mode == BendMode::Unlimited {
            height
        } else {
            height.clamp(bounds.low, bounds.high)
        };
        let phi = clamped_height / prepared.length * prepared.theta;
        let (sin_phi, cos_phi) = phi.sin_cos();
        let rest = height - clamped_height;
        let radius = prepared.radius;
        let xn = (radius - (radius - xm) * cos_phi + rest * sin_phi) * mirror;
        let bent_y = (radius - xm) * sin_phi + rest * cos_phi;
        let yn = bent_y * bounds.flip * mirror + bounds.origin_y;
        *position = frame.transform_point_to_parent([
            prepared.cos_angle * xn + prepared.sin_angle * zb,
            yn,
            -prepared.sin_angle * xn + prepared.cos_angle * zb,
        ]);
        if let Some(normal) = normal {
            let eval = BendEval {
                bounds,
                cos_angle: prepared.cos_angle,
                sin_angle: prepared.sin_angle,
                cos_phi,
                sin_phi,
                height,
                xm,
                radius,
                theta: prepared.theta,
            };
            bend_normal(self, frame, &eval, normal);
        }
    }

    pub(crate) fn apply_batch(
        &self,
        frame: &DeformerFrame,
        positions: &mut [Vec3],
        normals: &mut [Vec3],
    ) {
        let Some(prepared) = self.prepare() else {
            return;
        };
        for (index, position) in positions.iter_mut().enumerate() {
            self.apply_prepared(&prepared, frame, position, normals.get_mut(index));
        }
    }
}
