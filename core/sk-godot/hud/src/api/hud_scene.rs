use crate::model::BindingInfo;
use godot::builtin::Variant;
use godot::obj::Gd;
use sk_godot_preview::object::SkPreview;

pub trait HudScene {
    fn preview(&self) -> Option<Gd<SkPreview>>;
    fn is_playing(&self) -> bool;
    fn speed(&self) -> f64;
    fn renderer(&self) -> String;
    fn renderer_status(&self) -> String;
    fn bindings(&self) -> Vec<BindingInfo>;
    fn preview_value(&self, id: &str, default: Variant) -> Variant;
}
