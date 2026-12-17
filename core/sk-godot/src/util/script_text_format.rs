use crate::model::ScriptValueError;
use godot::builtin::{GString, VarArray, VariantOperator};
use godot::meta::ToGodot;

pub(crate) fn format_script_text(
    template: &str,
    values: &VarArray,
) -> Result<GString, ScriptValueError> {
    let template_variant = GString::from(template).to_variant();
    let formatted = template_variant.evaluate(&values.to_variant(), VariantOperator::MODULO);
    let text = formatted.and_then(|result| result.try_to::<GString>().ok());
    text.ok_or_else(|| ScriptValueError::Format {
        template: template.to_owned(),
    })
}
