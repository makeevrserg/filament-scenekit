use godot::classes::Object;
use godot::obj::Gd;

#[derive(Debug, Clone)]
pub struct BindingInfo {
    pub object: Gd<Object>,
    pub id: String,
    pub kind: String,
}
