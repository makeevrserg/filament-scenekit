use crate::model::ParamDefault;
use godot::builtin::Variant;
use godot::meta::ToGodot;

impl ParamDefault {
    pub fn to_param_variant(&self) -> Option<Variant> {
        match self {
            Self::Float(value) => Some(value.to_variant()),
            Self::Int(value) => Some(value.to_variant()),
            Self::Bool(value) => Some(value.to_variant()),
            Self::Text(value) => Some(value.to_variant()),
            Self::Vec3(value) => Some(value.to_variant()),
            Self::Vec3i(value) => Some(value.to_variant()),
            Self::Color(value) => Some(value.to_variant()),
            Self::EmptyNodePath => Some(godot::builtin::NodePath::default().to_variant()),
            Self::EmptyStrings => Some(godot::builtin::PackedStringArray::new().to_variant()),
            Self::Empty => None,
        }
    }
}
