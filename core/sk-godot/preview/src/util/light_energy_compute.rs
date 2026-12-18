use godot::classes::{DirectionalLight3D, Light3D};
use godot::obj::Gd;
use std::ops::Div;

const POINT_LIGHT_DIVISOR: f64 = 250_000.0;
const DIRECTIONAL_LIGHT_DIVISOR: f64 = 120_000.0;

pub(crate) fn compute_light_energy(light: &Gd<Light3D>, intensity: f64) -> f64 {
    if intensity <= 0.0 {
        return 0.0;
    }
    let is_directional = light.clone().try_cast::<DirectionalLight3D>().is_ok();
    let divisor = if is_directional {
        DIRECTIONAL_LIGHT_DIVISOR
    } else {
        POINT_LIGHT_DIVISOR
    };
    intensity.div(divisor).clamp(0.0, 6.0)
}
