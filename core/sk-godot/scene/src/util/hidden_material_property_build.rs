use godot::builtin::{GString, StringName, VariantType};
use godot::register::info::{PropertyHint, PropertyHintInfo, PropertyInfo, PropertyUsageFlags};

pub(crate) fn build_hidden_material_property(name: &str) -> PropertyInfo {
    PropertyInfo {
        variant_type: VariantType::OBJECT,
        class_name: StringName::default(),
        property_name: StringName::from(name),
        hint_info: PropertyHintInfo {
            hint: PropertyHint::RESOURCE_TYPE,
            hint_string: GString::from("SKMaterial"),
        },
        usage: PropertyUsageFlags::NONE,
    }
}
