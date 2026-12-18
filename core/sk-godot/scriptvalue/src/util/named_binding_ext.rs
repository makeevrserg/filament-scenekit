use crate::util::{ValueExt, insert_entry};
use godot::builtin::VarDictionary;
use sk_core::scene::model::NamedBinding;

pub trait NamedBindingExt {
    fn to_var_dictionary(&self) -> VarDictionary;
}

impl NamedBindingExt for [NamedBinding] {
    fn to_var_dictionary(&self) -> VarDictionary {
        let mut out = VarDictionary::new();
        for binding in self {
            insert_entry(&mut out, &binding.id, binding.value.to_variant());
        }
        out
    }
}
