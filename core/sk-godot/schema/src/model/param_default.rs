use godot::builtin::{Color, Vector3, Vector3i};

#[derive(Debug, Clone, PartialEq)]
pub enum ParamDefault {
    Float(f64),
    Int(i64),
    Bool(bool),
    Text(String),
    Vec3(Vector3),
    Vec3i(Vector3i),
    Color(Color),
    EmptyNodePath,
    EmptyStrings,
    Empty,
}
