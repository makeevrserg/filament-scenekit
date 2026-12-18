use crate::util::{format_float_literal, format_vec3_literal};
use godot::builtin::VarDictionary;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt};

pub(crate) fn build_gradient_color(
    sorted: &[VarDictionary],
    position_variable: &str,
    is_smooth: bool,
) -> Result<String, ScriptValueError> {
    let Some(first) = sorted.first() else {
        return Ok(format!("vec3({position_variable})"));
    };
    let first_color = first.read_entry("color")?.to_script_array()?;
    sorted
        .windows(2)
        .try_fold(format_vec3_literal(&first_color)?, |color_expr, pair| {
            let current_color = pair[1].read_entry("color")?.to_script_array()?;
            let previous_position = pair[0].read_entry("position")?.to_script_float()?;
            let current_position = pair[1].read_entry("position")?.to_script_float()?;
            let previous = format_float_literal(previous_position);
            let current = format_float_literal(current_position);
            let factor = format!(
                "clamp(({position_variable} - {previous}) / max({current} - {previous}, 1e-6), 0.0, 1.0)"
            );
            let factor = if is_smooth {
                format!("smoothstep(0.0, 1.0, {factor})")
            } else {
                factor
            };
            let color = format_vec3_literal(&current_color)?;
            Ok(format!("mix({color_expr}, {color}, {factor})"))
        })
}
