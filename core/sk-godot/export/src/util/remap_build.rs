use godot::builtin::{VarArray, VarDictionary, VariantType, varray, vdict};
use godot::classes::curve::TangentMode;
use godot::classes::{Curve, Object};
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VarArrayExt, VarDictionaryExt, VariantExt};

fn build_explicit_points(source: &VarArray) -> Result<VarArray, ScriptValueError> {
    let mut points = VarArray::new();
    for item in source.iter_shared() {
        if item.get_type() != VariantType::DICTIONARY {
            continue;
        }
        let item = item.to_script_dictionary()?;
        let x = item.resolve_entry("x", 0.0).to_script_float()?;
        let y = item.resolve_entry("y", 0.0).to_script_float()?;
        let interpolation = item.resolve_entry("interpolation", "bezier").stringify();
        let mut point = vdict! { "x" => x, "y" => y, "interpolation" => &interpolation };
        for key in ["tangentIn", "tangentOut"] {
            let Some(pair) = item.get(key) else {
                continue;
            };
            let pair = pair.to_script_array()?;
            let first = pair.read_element(0)?.to_script_float()?;
            let second = pair.read_element(1)?.to_script_float()?;
            point.set(key, &varray![first, second]);
        }
        points.push(&point);
    }
    Ok(points)
}

fn build_curve_points(curve: &Gd<Curve>) -> VarArray {
    let mut points = VarArray::new();
    let count = curve.get_point_count();
    for index in 0..count {
        let position = curve.get_point_position(index);
        let x = f64::from(position.x);
        let mut point = vdict! { "x" => x, "y" => f64::from(position.y) };
        let is_linear_out = curve.get_point_right_mode(index) == TangentMode::LINEAR;
        let interpolation = if is_linear_out { "linear" } else { "bezier" };
        point.set("interpolation", interpolation);
        if index + 1 < count && !is_linear_out {
            let next_x = f64::from(curve.get_point_position(index + 1).x);
            let dx = (next_x - x) / 3.0;
            let tangent = f64::from(curve.get_point_right_tangent(index)) * dx;
            point.set("tangentOut", &varray![dx, tangent]);
        }
        if index > 0 && curve.get_point_left_mode(index) != TangentMode::LINEAR {
            let previous_x = f64::from(curve.get_point_position(index - 1).x);
            let dx = -(x - previous_x) / 3.0;
            let tangent = f64::from(curve.get_point_left_tangent(index)) * dx;
            point.set("tangentIn", &varray![dx, tangent]);
        }
        points.push(&point);
    }
    points
}

pub(crate) fn build_remap(remap: &Gd<Object>) -> Result<VarDictionary, ScriptValueError> {
    let mut remap_out = vdict! {
        "enabled" => &remap.read_property("enabled"),
        "strength" => &remap.read_property("strength"),
        "invert" => &remap.read_property("invert"),
        "innerOffset" => &remap.read_property("innerOffset"),
        "min" => &remap.read_property("min"),
        "max" => &remap.read_property("max"),
        "minMaxMode" => &remap.read_property("minMaxMode"),
        "clampMin" => &remap.read_property("clampMin"),
        "clampMax" => &remap.read_property("clampMax"),
        "multiplier" => &remap.read_property("multiplier"),
        "contour" => &vdict! { "mode" => "none" },
    };
    let contour_points = remap.read_property("contour_points").to_script_array()?;
    let contour = remap.read_property("contour").try_to::<Gd<Curve>>().ok();
    let points = if !contour_points.is_empty() {
        Some(build_explicit_points(&contour_points)?)
    } else {
        contour
            .filter(|curve| curve.get_point_count() > 0)
            .map(|curve| build_curve_points(&curve))
    };
    if let Some(points) = points {
        let curve = vdict! { "points" => &points };
        remap_out.set("contour", &vdict! { "mode" => "curve", "curve" => &curve });
    }
    Ok(remap_out)
}
