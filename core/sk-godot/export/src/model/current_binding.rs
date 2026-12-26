use sk_godot_renderer::model::BindingValue;

#[derive(Debug, Clone, PartialEq)]
pub struct CurrentBinding {
    pub id: String,
    pub value: BindingValue,
}
