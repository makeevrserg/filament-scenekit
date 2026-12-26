use godot::builtin::VarDictionary;

pub(crate) fn build_initial_export_report() -> VarDictionary {
    let mut report = VarDictionary::new();
    report.set("ok", true);
    report.set("matgen", &VarDictionary::new());
    report.set("matgen_mobile", &VarDictionary::new());
    report.set("pack", &VarDictionary::new());
    report.set("first_frame", &VarDictionary::new());
    report
}
