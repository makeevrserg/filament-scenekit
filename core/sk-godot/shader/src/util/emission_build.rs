use crate::util::{format_float_literal, format_vec3_literal};
use godot::builtin::{VarDictionary, varray};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt};

const EMISSION_SCALE: f64 = 0.02;

pub(crate) fn build_emission(
    emissive_expr: Option<&str>,
    rim: &VarDictionary,
) -> Result<String, ScriptValueError> {
    let scale = format_float_literal(EMISSION_SCALE);
    let emission = match emissive_expr {
        Some(emissive_expr) => {
            format!("max({emissive_expr}.rgb, vec3(0.0)) * u_strength * {scale}")
        }
        None => format!("u_emissive * u_strength * {scale}"),
    };
    if rim.is_empty() {
        return Ok(emission);
    }
    let rim_color = rim
        .resolve_entry("color", varray![0, 0, 0])
        .to_script_array()?;
    let color = format_vec3_literal(&rim_color)?;
    let power = format_float_literal(rim.resolve_entry("power", 3.0).to_script_float()?);
    Ok(format!(
        "{emission} + {color} * pow(max(1.0 - dot(NORMAL, VIEW), 0.0), max({power}, 0.001))"
    ))
}
