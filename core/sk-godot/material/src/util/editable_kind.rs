use godot::builtin::VariantType;

pub(crate) fn is_editable_kind(kind: VariantType) -> bool {
    [
        VariantType::FLOAT,
        VariantType::INT,
        VariantType::BOOL,
        VariantType::VECTOR3,
        VariantType::COLOR,
    ]
    .contains(&kind)
}
