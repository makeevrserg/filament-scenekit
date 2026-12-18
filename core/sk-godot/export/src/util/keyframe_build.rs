use godot::builtin::{Color, GString, VarArray, VarDictionary, Variant, VariantType, Vector3, varray, vdict};
use godot::classes::Animation;
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::VariantExt;

pub(crate) fn build_bezier_keys(animation: &Gd<Animation>, track: i32, scale: f64) -> VarArray {
    let mut keys = VarArray::new();
    for key in 0..animation.track_get_key_count(track) {
        let value = f64::from(animation.bezier_track_get_key_value(track, key)) * scale;
        let handle_in = animation.bezier_track_get_key_in_handle(track, key);
        let handle_out = animation.bezier_track_get_key_out_handle(track, key);
        let tangent_in = vdict! {
            "dt" => f64::from(handle_in.x),
            "dv" => f64::from(handle_in.y) * scale,
        };
        let tangent_out = vdict! {
            "dt" => f64::from(handle_out.x),
            "dv" => f64::from(handle_out.y) * scale,
        };
        keys.push(&vdict! {
            "time" => animation.track_get_key_time(track, key),
            "value" => &vdict! { "kind" => "number", "value" => value },
            "interpolation" => "spline",
            "tangentMode" => "custom",
            "tangentIn" => &tangent_in,
            "tangentOut" => &tangent_out,
        });
    }
    keys
}

pub(crate) fn convert_value(raw: &Variant, scale: f64) -> Result<VarDictionary, ScriptValueError> {
    let value_type = raw.get_type();
    if value_type == VariantType::FLOAT || value_type == VariantType::INT {
        let value = raw.to_script_float()? * scale;
        return Ok(vdict! { "kind" => "number", "value" => value });
    }
    if value_type == VariantType::BOOL {
        return Ok(vdict! { "kind" => "bool", "value" => raw });
    }
    if value_type == VariantType::VECTOR3 {
        let vector = raw.try_to::<Vector3>().unwrap_or_default();
        let components = varray![
            f64::from(vector.x),
            f64::from(vector.y),
            f64::from(vector.z),
        ];
        return Ok(vdict! { "kind" => "vec3", "value" => &components });
    }
    if value_type == VariantType::COLOR {
        let color = raw.try_to::<Color>().unwrap_or_default();
        let components = vdict! {
            "r" => f64::from(color.r),
            "g" => f64::from(color.g),
            "b" => f64::from(color.b),
        };
        return Ok(vdict! { "kind" => "color", "value" => &components });
    }
    Ok(VarDictionary::new())
}

pub(crate) fn read_key_kind(key: &Variant) -> GString {
    key.to_script_dictionary()
        .ok()
        .and_then(|key| key.get("value"))
        .and_then(|value| value.to_script_dictionary().ok())
        .and_then(|value| value.get("kind"))
        .map_or_else(|| GString::from("number"), |kind| kind.stringify())
}
