use godot::builtin::{AnyArray, AnyDictionary, PackedFloat32Array, VarArray, VarDictionary, Variant};
use sk_godot_scriptvalue::util::{AnyArrayExt, AnyDictionaryExt};

pub fn read_variant_array(value: &Variant) -> Option<VarArray> {
    value
        .try_to::<AnyArray>()
        .ok()
        .map(AnyArrayExt::into_var_array)
}

pub fn read_variant_dictionary(value: &Variant) -> Option<VarDictionary> {
    value
        .try_to::<AnyDictionary>()
        .ok()
        .map(AnyDictionaryExt::into_var_dictionary)
}

pub fn read_number_list(value: &Variant) -> Vec<f64> {
    if let Ok(packed) = value.try_to::<PackedFloat32Array>() {
        return packed
            .as_slice()
            .iter()
            .map(|component| f64::from(*component))
            .collect();
    }
    read_variant_array(value)
        .map(|list| {
            list.iter_shared()
                .filter_map(|component| component.try_to_relaxed::<f64>().ok())
                .collect()
        })
        .unwrap_or_default()
}
