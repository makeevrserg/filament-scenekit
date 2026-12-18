use godot::builtin::{Array, GString, Variant};
use godot::classes::{Curve, Resource};
use godot::obj::{Base, Gd, WithBaseField};
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKRemap)]
pub struct SkRemap {
    base: Base<Resource>,
    #[export]
    #[var(set = set_enabled)]
    #[init(val = true)]
    enabled: bool,
    #[export(range = (0.0, 1.0, 0.001, or_greater))]
    #[var(set = set_strength)]
    #[init(val = 1.0)]
    strength: f64,
    #[export]
    #[var(set = set_invert)]
    invert: bool,
    #[export(range = (0.0, 1.0, 0.001))]
    #[var(rename = innerOffset, set = set_inner_offset)]
    inner_offset: f64,
    #[export(range = (-100.0, 100.0, 0.001, or_greater, or_less))]
    #[var(rename = min, set = set_min)]
    min_value: f64,
    #[export(range = (-100.0, 100.0, 0.001, or_greater, or_less))]
    #[var(rename = max, set = set_max)]
    #[init(val = 1.0)]
    max_value: f64,
    #[export]
    #[var(rename = minMaxMode)]
    #[init(val = GString::from("remap"))]
    min_max_mode: GString,
    #[export]
    #[var(rename = clampMin, set = set_clamp_min)]
    clamp_min: bool,
    #[export]
    #[var(rename = clampMax, set = set_clamp_max)]
    clamp_max: bool,
    #[export(range = (-100.0, 100.0, 0.001, or_greater, or_less))]
    #[var(set = set_multiplier)]
    #[init(val = 1.0)]
    multiplier: f64,
    #[export]
    #[var(set = set_contour)]
    contour: Option<Gd<Curve>>,
    #[export]
    #[var(set = set_contour_points)]
    contour_points: Array<Variant>,
}

#[godot_api]
impl SkRemap {
    #[func]
    fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_strength(&mut self, value: f64) {
        self.strength = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_invert(&mut self, value: bool) {
        self.invert = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_inner_offset(&mut self, value: f64) {
        self.inner_offset = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_min(&mut self, value: f64) {
        self.min_value = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_max(&mut self, value: f64) {
        self.max_value = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_clamp_min(&mut self, value: bool) {
        self.clamp_min = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_clamp_max(&mut self, value: bool) {
        self.clamp_max = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_multiplier(&mut self, value: f64) {
        self.multiplier = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_contour(&mut self, value: Option<Gd<Curve>>) {
        self.contour = value;
        self.base_mut().emit_changed();
    }

    #[func]
    fn set_contour_points(&mut self, value: Array<Variant>) {
        self.contour_points = value;
        self.base_mut().emit_changed();
    }
}
