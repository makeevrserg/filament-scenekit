use godot::classes::Node3D;
use godot::obj::{EngineEnum, Gd};

const ROTATION_ORDERS: [&str; 6] = ["xyz", "xzy", "yxz", "yzx", "zxy", "zyx"];

pub(crate) fn select_rotation_order(node: &Gd<Node3D>) -> &'static str {
    let order = node.get_rotation_order().ord().clamp(0, 5) as usize;
    ROTATION_ORDERS.get(order).copied().unwrap_or("xyz")
}
