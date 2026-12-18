use godot::builtin::{VarArray, VarDictionary};
use godot::classes::Gradient;
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_manifest::object::SkManifestBuilder;

fn build_stop(position: f64, color: [f64; 3]) -> VarDictionary {
    let mut stop = VarDictionary::new();
    stop.set("position", position);
    let mut components = VarArray::new();
    for component in color {
        components.push(&component.to_variant());
    }
    stop.set("color", &components);
    stop
}

pub(crate) fn build_stop_list(gradient: Option<&Gd<Gradient>>) -> VarArray {
    let mut stops = VarArray::new();
    let Some(gradient) = gradient else {
        stops.push(&build_stop(0.0, [0.0, 0.0, 0.0]).to_variant());
        stops.push(&build_stop(1.0, [1.0, 1.0, 1.0]).to_variant());
        return stops;
    };
    for index in 0..gradient.get_point_count() {
        let mut stop = VarDictionary::new();
        stop.set("position", f64::from(gradient.get_offset(index)));
        stop.set("color", &SkManifestBuilder::rgb(gradient.get_color(index)));
        stops.push(&stop.to_variant());
    }
    stops
}
