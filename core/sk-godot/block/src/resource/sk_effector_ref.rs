use godot::builtin::NodePath;
use godot::classes::Resource;
use godot::obj::Base;
use godot::register::GodotClass;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKEffectorRef)]
pub struct SkEffectorRef {
    base: Base<Resource>,
    #[export]
    node: NodePath,
    #[export]
    #[init(val = true)]
    enabled: bool,
}
