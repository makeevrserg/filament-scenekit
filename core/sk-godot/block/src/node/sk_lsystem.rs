use crate::api::BlockWarnings;
use godot::builtin::{GString, PackedStringArray, VarDictionary, vdict};
use godot::classes::{INode3D, Node, Node3D};
use godot::obj::{Base, Gd};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_schema::object::SkSchema;
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = Node3D, rename = SKLSystem)]
pub struct SkLSystem {
    base: Base<Node3D>,
    warnings: Option<Rc<dyn BlockWarnings>>,
    #[export]
    uid: GString,
    #[export(multiline)]
    #[init(val = GString::from("F"))]
    premise: GString,
    #[export(multiline)]
    rules: GString,
    #[export]
    generator_id: GString,
    #[export]
    #[var(rename = contextIgnore)]
    context_ignore: GString,
    #[export(range = (0.0, 200.0, 0.01, or_greater))]
    #[init(val = 5.0)]
    growth: f64,
    #[export]
    values: VarDictionary,
    #[export]
    params: VarDictionary,
    #[export]
    #[init(val = SkLSystem::build_default_curve())]
    curve: VarDictionary,
    #[export]
    render: VarDictionary,
    #[export]
    modules: VarDictionary,
    #[export]
    pens: VarDictionary,
    #[export]
    pulse: VarDictionary,
}

impl SkLSystem {

    pub(crate) fn set_warnings(&mut self, source: Option<Rc<dyn BlockWarnings>>) {
        self.warnings = source;
    }

    fn read_warnings(this: &Gd<Self>) -> PackedStringArray {
        let source = this.bind().warnings.clone();
        source.map_or_else(PackedStringArray::new, |source| {
            source.warnings(&this.clone().upcast::<Node>())
        })
    }

    fn build_default_curve() -> VarDictionary {
        vdict! { "type" => "catmull_rom", "subdivisions" => 4, "tension" => 0.5 }
    }
}

#[godot_api]
impl SkLSystem {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn param_values(&self) -> VarDictionary {
        VarDictionary::new()
    }

    #[func]
    fn param_schema(&self) -> Option<Gd<SkSchema>> {
        None
    }
}

#[godot_api]
impl INode3D for SkLSystem {
    fn enter_tree(&mut self) {
        self.ensure_uid();
    }

    #[func(gd_self)]
    fn get_configuration_warnings(this: Gd<Self>) -> PackedStringArray {
        Self::read_warnings(&this)
    }
}
