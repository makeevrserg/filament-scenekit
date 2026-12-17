use godot::builtin::{AnyDictionary, VarDictionary};

pub(crate) trait AnyDictionaryExt {
    fn into_var_dictionary(self) -> VarDictionary;
}

impl AnyDictionaryExt for AnyDictionary {
    fn into_var_dictionary(self) -> VarDictionary {
        self.try_cast_var_dictionary()
            .unwrap_or_else(|typed_dictionary| typed_dictionary.iter_shared().collect())
    }
}
