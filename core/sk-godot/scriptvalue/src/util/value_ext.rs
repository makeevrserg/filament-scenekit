use godot::builtin::{GString, PackedFloat32Array, Variant};
use godot::meta::ToGodot;
use sk_core::value::model::Value;

pub trait ValueExt {
    fn to_variant(&self) -> Variant;
}

impl ValueExt for Value {
    fn to_variant(&self) -> Variant {
        match self {
            Value::Number(number) => number.to_variant(),
            Value::Bool(flag) => flag.to_variant(),
            Value::Text(text) => GString::from(text.as_str()).to_variant(),
            Value::Vector(components) => {
                let floats: Vec<f32> = components
                    .iter()
                    .map(|component| *component as f32)
                    .collect();
                PackedFloat32Array::from(floats).to_variant()
            }
        }
    }
}
