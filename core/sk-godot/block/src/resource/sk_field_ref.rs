use godot::builtin::{GString, NodePath};
use godot::classes::Resource;
use godot::obj::Base;
use godot::register::GodotClass;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKFieldRef)]
pub struct SkFieldRef {
    base: Base<Resource>,
    #[export]
    node: NodePath,
    #[export]
    #[init(val = true)]
    enabled: bool,
    #[export(range = (0.0, 1.0, 0.001, or_greater))]
    #[init(val = 1.0)]
    opacity: f64,
    #[export]
    #[var(hint = ENUM, hint_string = "normal,add,subtract,multiply,max,min")]
    #[init(val = GString::from("normal"))]
    blend: GString,
    #[export]
    #[init(val = true)]
    value: bool,
    #[export]
    #[init(val = true)]
    color: bool,
    #[export]
    #[init(val = true)]
    direction: bool,
}
