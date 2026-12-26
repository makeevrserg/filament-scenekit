use sk_godot_renderer::model::BindingValue;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CurrentBinding {
    pub(crate) id: String,
    pub(crate) value: BindingValue,
}
