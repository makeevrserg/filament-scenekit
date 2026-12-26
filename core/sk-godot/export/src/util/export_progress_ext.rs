use crate::model::{ExportProgress, ExportStepOutcome, ExportStepResult};
use godot::builtin::{GString, VarDictionary, vdict};
use std::iter;

impl ExportProgress {
    pub(crate) fn enter_step(&self, index: usize) -> ExportProgress {
        ExportProgress {
            step_index: index,
            ..self.clone()
        }
    }

    pub(crate) fn add_outcome(
        &self,
        key: &'static str,
        outcome: ExportStepOutcome,
    ) -> ExportProgress {
        match outcome {
            ExportStepOutcome::Finished { code, output } => {
                let result = ExportStepResult { key, code, output };
                ExportProgress {
                    results: self.results.iter().cloned().chain(iter::once(result)).collect(),
                    is_done: code != 0,
                    ..self.clone()
                }
            }
            ExportStepOutcome::Cancelled => ExportProgress {
                is_done: true,
                is_cancelled: true,
                ..self.clone()
            },
        }
    }

    pub(crate) fn complete(&self) -> ExportProgress {
        ExportProgress {
            is_done: true,
            is_ok: true,
            ..self.clone()
        }
    }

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
