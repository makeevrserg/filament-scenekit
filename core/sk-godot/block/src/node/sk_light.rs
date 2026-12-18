use crate::api::BlockWarnings;
use godot::builtin::{Color, GString, PackedStringArray, VarDictionary};
use godot::classes::{Engine, INode3D, Node, Node3D};
use godot::obj::{Base, Gd, Singleton, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_schema::object::SkSchema;
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = Node3D, rename = SKLight)]
pub struct SkLight {
    base: Base<Node3D>,
    warnings: Option<Rc<dyn BlockWarnings>>,
    #[export]
    uid: GString,
    #[export]
    #[var(rename = lightType, hint = ENUM, hint_string = "point,directional,spot", set = set_light_type)]
    #[init(val = GString::from("point"))]
    light_type: GString,
    #[export]
    #[var(set = set_color)]
    #[init(val = Color::WHITE)]
    color: Color,
    #[export(range = (0.0, 100000000.0, 1.0, exp, or_greater))]
    #[var(set = set_intensity)]
    #[init(val = 1000.0)]
    intensity: f64,
    #[export(range = (0.0, 1000000.0, 0.01, or_greater))]
    #[var(rename = range, set = set_range)]
    #[init(val = 10.0)]
    light_range: f64,
    #[export(range = (0.0, std::f64::consts::PI, 0.0001, radians_as_degrees))]
    #[var(rename = innerConeAngle, set = set_inner_cone_angle)]
    inner_cone_angle: f64,
    #[export(range = (0.0, std::f64::consts::PI, 0.0001, radians_as_degrees))]
    #[var(rename = outerConeAngle, set = set_outer_cone_angle)]
    #[init(val = 7854.0 / 10000.0)]
    outer_cone_angle: f64,
    #[export]
    #[var(rename = castShadows, set = set_cast_shadows)]
    cast_shadows: bool,
}

impl SkLight {
    fn refresh_warnings(block: &Gd<Node>) {
        if block.is_inside_tree() && Engine::singleton().is_editor_hint() {
            block.clone().update_configuration_warnings();
        }
    }

    fn announce_block_changed(this: &Gd<Self>) {
        this.signals().block_changed().emit();
        Self::refresh_warnings(&this.clone().upcast::<Node>());
    }

    pub(crate) fn set_warnings(&mut self, source: Option<Rc<dyn BlockWarnings>>) {
        self.warnings = source;
    }

    fn read_warnings(this: &Gd<Self>) -> PackedStringArray {
        let source = this.bind().warnings.clone();
        source.map_or_else(PackedStringArray::new, |source| {
            source.warnings(&this.clone().upcast::<Node>())
        })
    }

    fn announce_changed(&self) {
        Self::announce_block_changed(&self.to_gd());
    }
}

#[godot_api]
impl SkLight {
    #[signal]
    pub fn block_changed();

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

    #[func]
    fn set_light_type(&mut self, value: GString) {
        self.light_type = value;
        self.announce_changed();
    }

    #[func]
    fn set_color(&mut self, value: Color) {
        self.color = value;
        self.announce_changed();
    }

    #[func]
    fn set_intensity(&mut self, value: f64) {
        self.intensity = value;
        self.announce_changed();
    }

    #[func]
    fn set_range(&mut self, value: f64) {
        self.light_range = value;
        self.announce_changed();
    }

    #[func]
    fn set_inner_cone_angle(&mut self, value: f64) {
        self.inner_cone_angle = value;
        self.announce_changed();
    }

    #[func]
    fn set_outer_cone_angle(&mut self, value: f64) {
        self.outer_cone_angle = value;
        self.announce_changed();
    }

    #[func]
    fn set_cast_shadows(&mut self, value: bool) {
        self.cast_shadows = value;
        self.announce_changed();
    }
}

#[godot_api]
impl INode3D for SkLight {
    fn enter_tree(&mut self) {
        self.ensure_uid();
    }

    #[func(gd_self)]
    fn get_configuration_warnings(this: Gd<Self>) -> PackedStringArray {
        Self::read_warnings(&this)
    }
}
