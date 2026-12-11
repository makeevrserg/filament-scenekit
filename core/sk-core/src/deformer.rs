use serde::Deserialize;

use crate::manifest::Node;
use crate::math::{Quat, Vec3, normalize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Deformer {
    pub id: String,
    pub enabled: bool,
    pub params: DeformerParams,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DeformerParams {
    Bend(Bend),
    #[default]
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BendMode {
    #[default]
    Limited,
    Unlimited,
    WithinBox,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BendOrigin {
    #[default]
    Bottom,
    Top,
    #[serde(rename = "centerC")]
    CenterC,
    #[serde(rename = "centerS")]
    CenterS,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Bend {
    pub size: Vec3,
    pub alignment: String,
    pub mode: BendMode,
    pub strength: f32,
    pub angle: f32,
    pub keep_length: bool,
    pub origin: BendOrigin,
}

impl Default for Bend {
    fn default() -> Self {
        Self {
            size: [1.0; 3],
            alignment: "posY".into(),
            mode: BendMode::Limited,
            strength: 0.0,
            angle: 0.0,
            keep_length: true,
            origin: BendOrigin::Bottom,
        }
    }
}

pub struct BendStack {
    pub(crate) steps: Vec<BendStep>,
}

pub(crate) struct BendStep {
    pub(crate) frame: Frame,
    pub(crate) bend: Bend,
}

impl BendStack {
    pub fn apply(&self, positions: &mut [f32], normals: &mut [f32]) {
        for step in &self.steps {
            for (i, p) in positions.chunks_exact_mut(3).enumerate() {
                let mut v = [p[0], p[1], p[2]];
                match normals.get_mut(3 * i..3 * i + 3) {
                    Some(n) => {
                        let mut nv = [n[0], n[1], n[2]];
                        step.bend.apply(&step.frame, &mut v, Some(&mut nv));
                        n.copy_from_slice(&nv);
                    }
                    None => step.bend.apply(&step.frame, &mut v, None),
                }
                p.copy_from_slice(&v);
            }
        }
    }
}

pub(crate) struct Frame {
    translation: Vec3,
    rotation: Quat,
    scale: Vec3,
}

impl Frame {
    pub(crate) fn of(node: &Node) -> Self {
        Self { translation: node.translation, rotation: Quat::from_xyzw(node.rotation).normalized(), scale: node.scale }
    }

    fn inverse_rotation(&self) -> Quat {
        Quat { x: -self.rotation.x, y: -self.rotation.y, z: -self.rotation.z, w: self.rotation.w }
    }

    fn to_local(&self, p: Vec3) -> Vec3 {
        let v = self.inverse_rotation().rotate([p[0] - self.translation[0], p[1] - self.translation[1], p[2] - self.translation[2]]);
        [v[0] / self.scale[0], v[1] / self.scale[1], v[2] / self.scale[2]]
    }

    fn to_parent(&self, p: Vec3) -> Vec3 {
        let v = self.rotation.rotate([p[0] * self.scale[0], p[1] * self.scale[1], p[2] * self.scale[2]]);
        [v[0] + self.translation[0], v[1] + self.translation[1], v[2] + self.translation[2]]
    }

    fn normal_to_local(&self, n: Vec3) -> Vec3 {
        let v = self.inverse_rotation().rotate(n);
        [v[0] * self.scale[0], v[1] * self.scale[1], v[2] * self.scale[2]]
    }

    fn normal_to_parent(&self, n: Vec3) -> Vec3 {
        self.rotation.rotate([n[0] / self.scale[0], n[1] / self.scale[1], n[2] / self.scale[2]])
    }
}

impl Bend {
    pub(crate) fn apply(&self, frame: &Frame, position: &mut Vec3, normal: Option<&mut Vec3>) {
        let theta = self.strength.to_radians();
        let length = self.size[1];
        if theta.abs() < 1e-9 || length <= 0.0 {
            return;
        }
        let p = frame.to_local(*position);
        let (ca, sa) = (self.angle.to_radians().cos(), self.angle.to_radians().sin());
        let xb = ca * p[0] - sa * p[2];
        let zb = sa * p[0] + ca * p[2];
        let (y0, flip, lo, hi) = match self.origin {
            BendOrigin::Bottom => (-length / 2.0, 1.0, 0.0, length),
            BendOrigin::Top => (length / 2.0, -1.0, 0.0, length),
            BendOrigin::CenterC => (0.0, 1.0, -length / 2.0, length / 2.0),
            BendOrigin::CenterS => (0.0, 1.0, 0.0, length / 2.0),
        };
        let mirror = if self.origin == BendOrigin::CenterS && p[1] < 0.0 { -1.0 } else { 1.0 };
        if self.mode == BendMode::WithinBox && !(-length / 2.0..=length / 2.0).contains(&p[1]) {
            return;
        }
        let h = (p[1] - y0) * flip * mirror;
        let xm = xb * mirror;
        let hc = if self.mode == BendMode::Unlimited { h } else { h.clamp(lo, hi) };
        let radius = length / theta + if self.keep_length { 0.0 } else { self.size[0] / 2.0 };
        let phi = hc / length * theta;
        let (cp, sp) = (phi.cos(), phi.sin());
        let rest = h - hc;
        let xn = (radius - (radius - xm) * cp + rest * sp) * mirror;
        let yn = ((radius - xm) * sp + rest * cp) * flip * mirror + y0;
        *position = frame.to_parent([ca * xn + sa * zb, yn, -sa * xn + ca * zb]);
        if let Some(normal) = normal {
            let n = frame.normal_to_local(*normal);
            let nx = ca * n[0] - sa * n[2];
            let nz = sa * n[0] + ca * n[2];
            let bent = self.mode == BendMode::Unlimited || (lo..=hi).contains(&h);
            let stretch = if bent { (radius - xm) * theta / length } else { 1.0 };
            let ny = n[1] * flip / if stretch.abs() > 1e-9 { stretch } else { 1.0 };
            let rx = nx * cp + ny * sp;
            let ry = (-nx * sp + ny * cp) * flip;
            let local = [ca * rx + sa * nz, ry, -sa * rx + ca * nz];
            if let Some(n) = normalize(frame.normal_to_parent(local)) {
                *normal = n;
            }
        }
    }
}
