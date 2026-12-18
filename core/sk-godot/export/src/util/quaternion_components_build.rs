use godot::builtin::{Quaternion, VarArray, varray};
use godot::classes::Node3D;
use godot::meta::ToGodot;
use godot::obj::Gd;

pub(crate) fn build_quaternion_components(node: &Gd<Node3D>) -> VarArray {
    let rotation = node
        .get_basis()
        .to_variant()
        .call("get_rotation_quaternion", &[])
        .call("normalized", &[]);
    let quaternion = rotation.try_to::<Quaternion>().unwrap_or_default();
    varray![
        f64::from(quaternion.x),
        f64::from(quaternion.y),
        f64::from(quaternion.z),
        f64::from(quaternion.w),
    ]
}
