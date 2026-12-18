use crate::model::ExportProgress;
use godot::builtin::{GString, VarDictionary, vdict};

impl ExportProgress {
    pub(crate) fn to_step_reports(&self) -> VarDictionary {
        let mut reports = VarDictionary::new();
        for result in &self.results {
            let output = GString::from(&result.output);
            let report = vdict! { "code" => result.code, "output" => &output };
            reports.set(result.key, &report);
        }
        reports
    }
}
