use crate::util::{read_variant_array, read_variant_dictionary};
use godot::builtin::{GString, VarArray, VarDictionary, Variant};
use godot::meta::ToGodot;

pub trait ManifestReadExt {
    fn read_text(&self, key: &str) -> String;
    fn read_number(&self, key: &str, default: f64) -> f64;
    fn read_flag(&self, key: &str, default: bool) -> bool;
    fn read_list(&self, key: &str) -> VarArray;
    fn read_section(&self, key: &str) -> VarDictionary;
    fn read_sections(&self, key: &str) -> Vec<VarDictionary>;
    fn has_key(&self, key: &str) -> bool;
    fn read_value(&self, key: &str) -> Option<Variant>;
    fn read_value_or_nil(&self, key: &str) -> Variant;
}

impl ManifestReadExt for VarDictionary {
    fn read_text(&self, key: &str) -> String {
        self.get(&GString::from(key).to_variant())
            .filter(|value| !value.is_nil())
            .map(|value| value.stringify().to_string())
            .unwrap_or_default()
    }

    fn read_number(&self, key: &str, default: f64) -> f64 {
        self.get(&GString::from(key).to_variant())
            .and_then(|value| value.try_to_relaxed::<f64>().ok())
            .unwrap_or(default)
    }

    fn read_flag(&self, key: &str, default: bool) -> bool {
        self.get(&GString::from(key).to_variant())
            .map_or(default, |value| value.booleanize())
    }

    fn read_list(&self, key: &str) -> VarArray {
        self.get(&GString::from(key).to_variant())
            .and_then(|value| read_variant_array(&value))
            .unwrap_or_default()
    }

    fn read_section(&self, key: &str) -> VarDictionary {
        self.get(&GString::from(key).to_variant())
            .and_then(|value| read_variant_dictionary(&value))
            .unwrap_or_default()
    }

    fn read_sections(&self, key: &str) -> Vec<VarDictionary> {
        self.read_list(key)
            .iter_shared()
            .filter_map(|entry| read_variant_dictionary(&entry))
            .collect()
    }

    fn read_value(&self, key: &str) -> Option<Variant> {
        self.get(&GString::from(key).to_variant())
    }

    fn read_value_or_nil(&self, key: &str) -> Variant {
        self.read_value(key).unwrap_or_default()
    }

    fn has_key(&self, key: &str) -> bool {
        self.contains_key(&GString::from(key).to_variant())
    }
}
