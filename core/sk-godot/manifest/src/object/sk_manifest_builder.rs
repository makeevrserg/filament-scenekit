use crate::util::{
    build_floats, build_name_uuid, build_random_uuid, convert_json_value, format_id_safe,
    format_snake_path, put_path_value, select_rotation_order,
};
use godot::builtin::{Color, GString, VarArray, VarDictionary, Variant, VariantType, Vector3};
use godot::classes::Node3D;
use godot::meta::ToGodot;
use godot::obj::Gd;
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKUtil)]
pub struct SkManifestBuilder;

#[godot_api]
impl SkManifestBuilder {
    #[func]
    pub fn new_uuid() -> GString {
        GString::from(&build_random_uuid())
    }

    #[func]
    pub fn uuid_from(text: GString) -> GString {
        GString::from(&build_name_uuid(&text.to_string()))
    }

    #[func]
    pub fn id_safe(text: GString) -> GString {
        GString::from(&format_id_safe(&text.to_string()))
    }

    #[func]
    pub fn rotation_order(node: Gd<Node3D>) -> GString {
        GString::from(select_rotation_order(&node))
    }

    #[func]
    pub fn rgb(color: Color) -> VarArray {
        build_floats(&[color.r, color.g, color.b])
    }

    #[func]
    pub fn rgba(color: Color) -> VarArray {
        build_floats(&[color.r, color.g, color.b, color.a])
    }

    #[func]
    pub fn vec3(vector: Vector3) -> VarArray {
        build_floats(&[vector.x, vector.y, vector.z])
    }

    #[func]
    fn json_value(value: Variant) -> Variant {
        convert_json_value(&value)
    }

    #[func]
    fn put_path(root: VarDictionary, path: GString, value: Variant) {
        put_path_value(&root, &path.to_string(), value);
    }

    #[func]
    fn typed_value(value: Variant) -> VarDictionary {
        let mut out = VarDictionary::new();
        let (kind, payload) = match value.get_type() {
            VariantType::BOOL => ("bool", value),
            VariantType::INT | VariantType::FLOAT => ("number", value),
            VariantType::STRING | VariantType::STRING_NAME => (
                "enum",
                GString::from(&value.stringify().to_string()).to_variant(),
            ),
            _ => ("number", 0_i64.to_variant()),
        };
        out.set("kind", kind);
        out.set("value", &payload);
        out
    }

    #[func]
    pub fn snake_path(path: GString) -> GString {
        GString::from(&format_snake_path(&path.to_string()))
    }
}
