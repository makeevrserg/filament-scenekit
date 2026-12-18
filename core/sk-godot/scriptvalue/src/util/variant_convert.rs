use crate::util::ValueExt;
use godot::builtin::{GString, VarDictionary, Variant, VariantType};
use godot::meta::ToGodot;
use sk_api::v1::command::Action;
use sk_api::v1::{SetBool, SetNumber, SetText};
use sk_core::scene::model::PropertyRef;
use sk_core::statemachine::model::CurrentLayerState;
use std::time::Duration;

pub fn resolve_duration(seconds: f64) -> Duration {
    Duration::try_from_secs_f64(seconds.max(0.0)).unwrap_or(Duration::ZERO)
}

pub fn insert_entry(dict: &mut VarDictionary, key: &str, value: impl ToGodot) {
    dict.set(&GString::from(key).to_variant(), &value.to_variant());
}

pub fn find_variant_action(id: String, value: &Variant) -> Option<Action> {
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

pub fn build_layer_states_dictionary<'a>(
    states: impl IntoIterator<Item = CurrentLayerState<'a>>,
) -> VarDictionary {
    let mut out = VarDictionary::new();
    for state in states {
        insert_entry(&mut out, state.layer, GString::from(state.state));
    }
    out
}

pub fn build_properties_dictionary<'a>(
    properties: impl IntoIterator<Item = PropertyRef<'a>>,
) -> VarDictionary {
    let mut out = VarDictionary::new();
    for property in properties {
        insert_entry(&mut out, property.pointer, property.value.to_variant());
    }
    out
}
