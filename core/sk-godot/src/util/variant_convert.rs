use godot::builtin::{GString, PackedFloat32Array, VarArray, VarDictionary, Variant, VariantType};
use godot::meta::ToGodot;
use sk_api::v1::command::Action;
use sk_api::v1::{SetBool, SetNumber, SetText};
use sk_core::scene::model::{GeneratorOutput, NamedBinding, PropertyRef};
use sk_core::statemachine::model::CurrentLayerState;
use sk_core::value::model::Value;
use std::time::Duration;

pub(crate) fn resolve_duration(seconds: f64) -> Duration {
    Duration::try_from_secs_f64(seconds.max(0.0)).unwrap_or(Duration::ZERO)
}

pub(crate) fn insert_entry(dict: &mut VarDictionary, key: &str, value: impl ToGodot) {
    dict.set(&GString::from(key).to_variant(), &value.to_variant());
}

pub(crate) fn build_value_variant(value: &Value) -> Variant {
    match value {
        Value::Number(number) => number.to_variant(),
        Value::Bool(flag) => flag.to_variant(),
        Value::Text(text) => GString::from(text.as_str()).to_variant(),
        Value::Vector(components) => {
            let floats: Vec<f32> = components
                .iter()
                .map(|component| *component as f32)
                .collect();
            PackedFloat32Array::from(floats).to_variant()
        }
    }
}

pub(crate) fn find_variant_action(id: String, value: &Variant) -> Option<Action> {
    let kind = value.get_type();
    if kind == VariantType::BOOL {
        Some(Action::SetBool(SetBool {
            id,
            value: value.to::<bool>(),
        }))
    } else if kind == VariantType::INT {
        Some(Action::SetNumber(SetNumber {
            id,
            value: value.to::<i64>() as f64,
        }))
    } else if kind == VariantType::FLOAT {
        Some(Action::SetNumber(SetNumber {
            id,
            value: value.to::<f64>(),
        }))
    } else if kind == VariantType::STRING || kind == VariantType::STRING_NAME {
        Some(Action::SetText(SetText {
            id,
            value: value.stringify().to_string(),
        }))
    } else {
        None
    }
}

pub(crate) fn build_generators_array(generators: &[GeneratorOutput]) -> VarArray {
    let mut out = VarArray::new();
    for generator in generators {
        let mut modules = VarArray::new();
        for module in &generator.modules {
            let mut entry = VarDictionary::new();
            insert_entry(&mut entry, "symbol", GString::from(module.symbol.as_str()));
            insert_entry(
                &mut entry,
                "datablock",
                GString::from(module.datablock.as_str()),
            );
            insert_entry(&mut entry, "count", module.transforms.len() as i64);
            modules.push(&entry.to_variant());
        }
        let mut entry = VarDictionary::new();
        insert_entry(&mut entry, "id", GString::from(generator.id.as_str()));
        insert_entry(&mut entry, "node", GString::from(generator.node.as_str()));
        insert_entry(&mut entry, "modules", modules);
        out.push(&entry.to_variant());
    }
    out
}

pub(crate) fn build_bindings_dictionary(bindings: &[NamedBinding]) -> VarDictionary {
    let mut out = VarDictionary::new();
    for binding in bindings {
        insert_entry(&mut out, &binding.id, build_value_variant(&binding.value));
    }
    out
}

pub(crate) fn build_layer_states_dictionary<'a>(
    states: impl IntoIterator<Item = CurrentLayerState<'a>>,
) -> VarDictionary {
    let mut out = VarDictionary::new();
    for state in states {
        insert_entry(&mut out, state.layer, GString::from(state.state));
    }
    out
}

pub(crate) fn build_properties_dictionary<'a>(
    properties: impl IntoIterator<Item = PropertyRef<'a>>,
) -> VarDictionary {
    let mut out = VarDictionary::new();
    for property in properties {
        insert_entry(
            &mut out,
            property.pointer,
            build_value_variant(property.value),
        );
    }
    out
}
