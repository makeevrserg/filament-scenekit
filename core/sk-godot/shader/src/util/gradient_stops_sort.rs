use godot::builtin::{Array, VarArray, VarDictionary};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt};
use std::cmp::Ordering;

pub(crate) fn sort_gradient_stops(
    stops: &VarArray,
) -> Result<Vec<VarDictionary>, ScriptValueError> {
    let dictionaries = stops
        .iter_shared()
        .map(|stop| stop.to_script_dictionary())
        .collect::<Result<Vec<VarDictionary>, ScriptValueError>>()?;
    if dictionaries.len() < 2 {
        return Ok(dictionaries);
    }
    let positions = dictionaries
        .iter()
        .map(|stop| stop.read_entry("position")?.to_script_float())
        .collect::<Result<Vec<f64>, ScriptValueError>>()?;
    let mut order: Array<i64> = (0..positions.len()).map(|index| index as i64).collect();
    order.sort_unstable_by(|left, right| {
        let left_position = positions[*left as usize];
        let right_position = positions[*right as usize];
        left_position
            .partial_cmp(&right_position)
            .unwrap_or(Ordering::Equal)
    });
    Ok(order
        .iter_shared()
        .map(|index| dictionaries[index as usize].clone())
        .collect())
}
