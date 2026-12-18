use godot::builtin::VarArray;
use godot::meta::ToGodot;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarArrayExt, VariantExt};

pub(crate) fn format_float_literal(value: f64) -> String {
    let text = value.to_variant().stringify().to_string();
    let is_integral = !text.contains('.') && !text.contains('e') && !text.contains('n');
    if is_integral {
        format!("{text}.0")
    } else {
        text
    }
}

fn format_component(value: &VarArray, index: usize) -> Result<String, ScriptValueError> {
    let component = value.read_element(index)?.to_script_float()?;
    Ok(format_float_literal(component))
}

pub(crate) fn format_vec3_literal(value: &VarArray) -> Result<String, ScriptValueError> {
    let x = format_component(value, 0)?;
    let y = format_component(value, 1)?;
    let z = format_component(value, 2)?;
    Ok(format!("vec3({x}, {y}, {z})"))
}

pub(crate) fn format_vec4_literal(value: &VarArray) -> Result<String, ScriptValueError> {
    let x = format_component(value, 0)?;
    let y = format_component(value, 1)?;
    let z = format_component(value, 2)?;
    let w = if value.len() > 3 {
        format_component(value, 3)?
    } else {
        format_float_literal(1.0)
    };
    Ok(format!("vec4({x}, {y}, {z}, {w})"))
}

pub(crate) fn format_identifier(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect()
}
