use crate::model::ScriptValueError;
use crate::util::VariantExt;
use godot::builtin::{GString, VarDictionary, Variant, VariantType};
use godot::meta::ToGodot;

pub(crate) trait VarDictionaryExt {
    fn resolve_entry(&self, key: &str, default: impl ToGodot) -> Variant;
    fn resolve_dictionary_entry(&self, key: &str) -> Result<VarDictionary, ScriptValueError>;
    fn read_entry(&self, key: &str) -> Result<Variant, ScriptValueError>;
}

impl VarDictionaryExt for VarDictionary {
    fn resolve_entry(&self, key: &str, default: impl ToGodot) -> Variant {
        self.get(&GString::from(key).to_variant())
            .unwrap_or_else(|| default.to_variant())
    }

    fn resolve_dictionary_entry(&self, key: &str) -> Result<VarDictionary, ScriptValueError> {
        let entry = self.resolve_entry(key, Variant::nil());
        if entry.get_type() != VariantType::DICTIONARY {
            return Ok(VarDictionary::new());
        }
        entry.to_script_dictionary()
    }

    fn read_entry(&self, key: &str) -> Result<Variant, ScriptValueError> {
        self.get(&GString::from(key).to_variant())
            .ok_or_else(|| ScriptValueError::MissingKey {
                key: key.to_owned(),
            })
    }
}
