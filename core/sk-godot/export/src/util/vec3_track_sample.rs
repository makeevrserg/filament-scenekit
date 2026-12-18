use godot::builtin::{VarDictionary, Variant, Vector2, varray, vdict};
use godot::classes::Animation;
use godot::classes::animation::{InterpolationType, TrackType};
use godot::global::is_zero_approx;
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::VariantExt;

pub(crate) fn detect_linear_tracks(
    animation: &Gd<Animation>,
    tracks: &VarDictionary,
) -> Result<bool, ScriptValueError> {
    for (_, track) in tracks.iter_shared() {
        let track = track.to_script_int()? as i32;
        let is_bezier = animation.track_get_type(track) == TrackType::BEZIER;
        let interpolation = animation.track_get_interpolation_type(track);
        if is_bezier || interpolation != InterpolationType::LINEAR {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn sample_component(
    animation: &Gd<Animation>,
    track: i32,
    at: i32,
    time: f64,
    component: &Variant,
    handles: &mut VarDictionary,
) -> Result<Variant, ScriptValueError> {
    if animation.track_get_type(track) != TrackType::BEZIER {
        let sampled = animation.value_track_interpolate(track, time);
        return Ok(sampled.to_script_float()?.to_variant());
    }
    if at < 0 {
        let interpolated = animation.bezier_track_interpolate(track, time);
        return Ok(f64::from(interpolated).to_variant());
    }
    let handle_in = animation.bezier_track_get_key_in_handle(track, at);
    let handle_out = animation.bezier_track_get_key_out_handle(track, at);
    handles.set(component, &varray![handle_in, handle_out]);
    Ok(f64::from(animation.bezier_track_get_key_value(track, at)).to_variant())
}

fn read_handle(pair: &Variant, side: usize) -> Result<Vector2, ScriptValueError> {
    let handle = pair.to_script_array()?.get(side).unwrap_or_default();
    handle
        .try_to::<Vector2>()
        .map_err(|_| ScriptValueError::Convert {
            expected: "Vector2",
            found: handle.get_type(),
        })
}

pub(crate) fn add_vec3_tangents(
    key: &mut VarDictionary,
    handles: &VarDictionary,
) -> Result<(), ScriptValueError> {
    let mut dt = [0.0_f64, 0.0_f64];
    let mut dv = [varray![0.0, 0.0, 0.0], varray![0.0, 0.0, 0.0]];
    for side in 0..2 {
        for (_, pair) in handles.iter_shared() {
            let handle = read_handle(&pair, side)?;
            if is_zero_approx(dt[side]) && !is_zero_approx(f64::from(handle.x)) {
                dt[side] = f64::from(handle.x);
            }
        }
        for (component, pair) in handles.iter_shared() {
            let handle = read_handle(&pair, side)?;
            let handle_x = f64::from(handle.x);
            if !is_zero_approx(handle_x) && !is_zero_approx(dt[side]) {
                let slope = f64::from(handle.y) * dt[side] / handle_x;
                dv[side].set(component.to_script_int()? as usize, &slope.to_variant());
            }
        }
    }
    if is_zero_approx(dt[0]) && is_zero_approx(dt[1]) {
        return Ok(());
    }
    key.set("tangentMode", "custom");
    if !is_zero_approx(dt[0]) {
        key.set("tangentIn", &vdict! { "dt" => dt[0], "dv" => &dv[0] });
    }
    if !is_zero_approx(dt[1]) {
        key.set("tangentOut", &vdict! { "dt" => dt[1], "dv" => &dv[1] });
    }
    Ok(())
}
