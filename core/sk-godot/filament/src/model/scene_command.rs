use sk_godot_renderer::model::BindingValue;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SceneCommand {
    SetBinding { id: String, value: BindingValue },
    FireTrigger { id: String },
    Advance { elapsed: Duration },
}
