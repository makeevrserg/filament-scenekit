use godot::builtin::VarDictionary;
use sk_godot_scriptvalue::util::VarDictionaryExt;

pub(crate) fn read_report_section(report: &VarDictionary, key: &str) -> VarDictionary {
    report
        .resolve_dictionary_entry(key)
        .unwrap_or_else(|_| VarDictionary::new())
}
