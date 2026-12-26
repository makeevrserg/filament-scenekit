use godot::builtin::{GString, PackedStringArray, VarDictionary, vdict};

pub(crate) fn build_failed_plan(target: &GString, warning: &str) -> VarDictionary {
    let mut warnings = PackedStringArray::new();
    warnings.push(warning);
    vdict! {
        "ok" => false,
        "dir" => target,
        "bundle" => "",
        "warnings" => &warnings,
        "matgen" => &VarDictionary::new(),
        "pack" => &VarDictionary::new(),
        "first_frame" => &VarDictionary::new(),
    }
}
