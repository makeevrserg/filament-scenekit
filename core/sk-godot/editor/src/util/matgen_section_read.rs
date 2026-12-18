use godot::builtin::VarDictionary;
use sk_godot_scriptvalue::util::VarDictionaryExt;

pub(crate) fn read_matgen_section(report: &VarDictionary) -> VarDictionary {
    report
        .resolve_dictionary_entry("matgen")
        .unwrap_or_else(|_| VarDictionary::new())
}
