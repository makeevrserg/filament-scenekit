use crate::model::CurrentBinding;
use godot::builtin::VarDictionary;
use godot::global::godot_error;
use sk_api::v1::command::Action;
use sk_godot_renderer::model::BindingValue;
use sk_godot_scriptvalue::util::find_variant_action;

pub(crate) fn read_current_bindings(values: &VarDictionary) -> Vec<CurrentBinding> {
    let mut bindings = Vec::new();
    for (id, value) in values.iter_shared() {
        let id = id.stringify().to_string();
        let value = match find_variant_action(id.clone(), &value) {
            Some(Action::SetBool(command)) => BindingValue::Bool(command.value),
            Some(Action::SetNumber(command)) => BindingValue::Number(command.value),
            Some(Action::SetText(command)) => BindingValue::Text(command.value),
            _ => {
                godot_error!("first frame: binding {id} has an unsupported value type");
                continue;
            }
        };
        bindings.push(CurrentBinding { id, value });
    }
    bindings
}
