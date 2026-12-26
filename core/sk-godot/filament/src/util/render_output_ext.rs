use crate::model::RenderOutput;

impl RenderOutput {
    pub(crate) fn append(self, newer: RenderOutput) -> RenderOutput {
        let mut warnings = self.warnings;
        warnings.extend(newer.warnings);
        if newer.frame.is_none() && newer.failure.is_none() {
            return RenderOutput { warnings, ..self };
        }
        RenderOutput { warnings, ..newer }
    }
}
