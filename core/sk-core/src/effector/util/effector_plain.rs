use crate::manifest::model::Plain;
use crate::math::model::Vec3;
use crate::math::util::{add, mul, mul_each};
use crate::scene::model::Instance;

pub(crate) fn apply_plain_transform(
    instance: &mut Instance,
    plain: &Plain,
    weight: f32,
    noise_position: Vec3,
    noise_rotation: Vec3,
    noise_scale: f32,
) {
    let factor = plain.strength * weight;
    instance.position = add(
        instance.position,
        mul(mul_each(plain.position, noise_position), factor),
    );
    instance.euler = add(
        instance.euler,
        mul(mul_each(plain.rotation, noise_rotation), factor),
    );
    let scale_factor = 1.0 + plain.scale * noise_scale * factor;
    instance.scale = mul(instance.scale, scale_factor.max(0.0));
}
