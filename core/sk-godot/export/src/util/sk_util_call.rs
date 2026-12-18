use godot::builtin::{Color, GString, Variant, Vector3};
use godot::classes::Node3D;
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_manifest::object::SkManifestBuilder;
use sk_godot_manifest::util::convert_json_value;
use sk_godot_scriptvalue::model::ScriptValueError;

fn read_argument<T: godot::meta::FromGodot>(
    arguments: &[Variant],
    expected: &'static str,
) -> Result<T, ScriptValueError> {
    let value = arguments.first().cloned().unwrap_or_default();
    value.try_to::<T>().map_err(|_| ScriptValueError::Convert {
        expected,
        found: value.get_type(),
    })
}

pub(crate) fn call_sk_util(
    method: &str,
    arguments: &[Variant],
) -> Result<Variant, ScriptValueError> {
    match method {
        "uuid_from" => Ok(SkManifestBuilder::uuid_from(read_argument::<GString>(
            arguments, "String",
        )?)
        .to_variant()),
        "id_safe" => Ok(SkManifestBuilder::id_safe(read_argument::<GString>(
            arguments, "String",
        )?)
        .to_variant()),
        "snake_path" => Ok(SkManifestBuilder::snake_path(read_argument::<GString>(
            arguments, "String",
        )?)
        .to_variant()),
        "vec3" => Ok(SkManifestBuilder::vec3(read_argument::<Vector3>(
            arguments, "Vector3",
        )?)
        .to_variant()),
        "rgb" => Ok(
            SkManifestBuilder::rgb(read_argument::<Color>(arguments, "Color")?).to_variant(),
        ),
        "rotation_order" => Ok(SkManifestBuilder::rotation_order(read_argument::<Gd<Node3D>>(
            arguments, "Node3D",
        )?)
        .to_variant()),
        "json_value" => Ok(convert_json_value(
            &arguments.first().cloned().unwrap_or_default(),
        )),
        _ => Err(ScriptValueError::Call {
            method: method.to_owned(),
        }),
    }
}
