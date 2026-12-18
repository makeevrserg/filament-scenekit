use godot::builtin::{Callable, VarDictionary};
use godot::classes::Node3D;
use godot::obj::Gd;
use sk_godot_schema::object::SkSchema;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VarDictionaryExt, VariantExt};

pub(crate) fn read_nested_section(
    node: &Gd<Node3D>,
    resolve: Option<Callable>,
    section: &str,
) -> Result<VarDictionary, ScriptValueError> {
    let schema_variant = node.call_script_method("param_schema", &[])?;
    let values = node.call_script_method("param_values", &[])?;
    let schema = schema_variant
        .try_to::<Gd<SkSchema>>()
        .map_err(|_| ScriptValueError::Convert {
            expected: "SKSchema",
            found: schema_variant.get_type(),
        })?;
    let values = values.to_script_dictionary()?;
    let nested = match resolve {
        Some(resolve) => schema.bind().nested_resolved(values, resolve, false),
        None => schema.bind().nested(values, false),
    };
    nested
        .resolve_entry(section, VarDictionary::new())
        .to_script_dictionary()
}
