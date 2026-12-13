use crate::deformer::model::DeformerFrame;
use crate::manifest::model::Node;
use crate::math::model::{Quat, Vec3};

pub(crate) fn build_deformer_frame(node: &Node) -> DeformerFrame {
    DeformerFrame {
        translation: node.translation,
        rotation: Quat::from(node.rotation).normalize(),
        scale: node.scale,
    }
}

impl DeformerFrame {
    fn invert_rotation(&self) -> Quat {
        Quat {
            x: -self.rotation.x,
            y: -self.rotation.y,
            z: -self.rotation.z,
            w: self.rotation.w,
        }
    }

    pub(crate) fn transform_point_to_local(&self, point: Vec3) -> Vec3 {
        let rotated = self.invert_rotation().rotate([
            point[0] - self.translation[0],
            point[1] - self.translation[1],
            point[2] - self.translation[2],
        ]);
        [
            rotated[0] / self.scale[0],
            rotated[1] / self.scale[1],
            rotated[2] / self.scale[2],
        ]
    }

    pub(crate) fn transform_point_to_parent(&self, point: Vec3) -> Vec3 {
        let rotated = self.rotation.rotate([
            point[0] * self.scale[0],
            point[1] * self.scale[1],
            point[2] * self.scale[2],
        ]);
        [
            rotated[0] + self.translation[0],
            rotated[1] + self.translation[1],
            rotated[2] + self.translation[2],
        ]
    }

    pub(crate) fn transform_normal_to_local(&self, normal: Vec3) -> Vec3 {
        let rotated = self.invert_rotation().rotate(normal);
        [
            rotated[0] * self.scale[0],
            rotated[1] * self.scale[1],
            rotated[2] * self.scale[2],
        ]
    }

    pub(crate) fn transform_normal_to_parent(&self, normal: Vec3) -> Vec3 {
        self.rotation.rotate([
            normal[0] / self.scale[0],
            normal[1] / self.scale[1],
            normal[2] / self.scale[2],
        ])
    }
}
