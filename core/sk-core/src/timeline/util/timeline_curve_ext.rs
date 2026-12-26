use crate::manifest::model::{Keyframe, Tangent};
use crate::timeline::model::{Interp, Key, TangentHandle, TimelineCurve};
use crate::value::model::Value;
use crate::value::util::find_value_from_json;
use std::time::Duration;

fn build_value_from_slice(components: &[f64]) -> Value {
    if components.len() == 1 {
        Value::Number(components[0])
    } else {
        Value::Vector(components.to_vec())
    }
}

fn solve_bezier_x(handle_x1: f64, handle_x2: f64, target_x: f64) -> f64 {
    if target_x <= 0.0 {
        return 0.0;
    }
    if target_x >= 1.0 {
        return 1.0;
    }
    let coeff_a = 3.0 * handle_x1 - 3.0 * handle_x2 + 1.0;
    let coeff_b = 3.0 * handle_x2 - 6.0 * handle_x1;
    let coeff_c = 3.0 * handle_x1;
    let mut low = 0.0_f64;
    let mut high = 1.0_f64;
    let mut param = target_x;
    for _ in 0..64 {
        let value = ((coeff_a * param + coeff_b) * param + coeff_c) * param;
        let error = value - target_x;
        if error == 0.0 {
            return param;
        }
        if error < 0.0 {
            low = param;
        } else {
            high = param;
        }
        if high - low <= 1e-12 {
            return 0.5 * (low + high);
        }
        let slope = (3.0 * coeff_a * param + 2.0 * coeff_b) * param + coeff_c;
        if slope.abs() > 1e-12 {
            let step = error / slope;
            let next = param - step;
            if step.abs() <= 1e-12 && next >= low && next <= high {
                return next;
            }
            if next > low && next < high {
                param = next;
                continue;
            }
        }
        param = 0.5 * (low + high);
    }
    0.5 * (low + high)
}

fn build_tangent_handle(tangent: Option<&Tangent>) -> Option<TangentHandle> {
    let tangent = tangent?;
    let dy = find_value_from_json(&tangent.dv)
        .map(|value| value.to_components())
        .unwrap_or_default();
    Some(TangentHandle {
        dx: f64::from(tangent.dt),
        dy,
    })
}

fn compute_auto_slope(keys: &[Key], index: usize, component: usize) -> f64 {
    if index == 0 || index + 1 >= keys.len() {
        return 0.0;
    }
    let prev = &keys[index - 1];
    let next = &keys[index + 1];
    let span = next.position - prev.position;
    match (prev.value.get(component), next.value.get(component)) {
        (Some(start), Some(end)) if span > 0.0 => (end - start) / span,
        _ => 0.0,
    }
}

fn compute_handle_dx(keys: &[Key], index: usize, outgoing: bool, span: f64) -> f64 {
    let key = &keys[index];
    let handle = if outgoing {
        key.tangent_out.as_ref()
    } else {
        key.tangent_in.as_ref()
    };
    let sign = if outgoing { 1.0 } else { -1.0 };
    let dx = handle.map_or(sign * span / 3.0, |entry| entry.dx);
    dx.clamp(-span, span)
}

fn compute_handle_dy(keys: &[Key], index: usize, outgoing: bool, dx: f64, component: usize) -> f64 {
    let key = &keys[index];
    let handle = if outgoing {
        key.tangent_out.as_ref()
    } else {
        key.tangent_in.as_ref()
    };
    match handle {
        Some(entry) => entry.dy.get(component).copied().unwrap_or(0.0),
        None => compute_auto_slope(keys, index, component) * dx,
    }
}

fn sample_linear(left: &[f64], right: &[f64], factor: f64) -> Value {
    match (left, right) {
        ([start], [end, ..]) => Value::Number(start + (end - start) * factor),
        _ => {
            let values: Vec<f64> = left
                .iter()
                .zip(right)
                .map(|(start, end)| start + (end - start) * factor)
                .collect();
            build_value_from_slice(&values)
        }
    }
}

fn sample_spline(keys: &[Key], index: usize, span: f64, factor: f64) -> Value {
    let left = &keys[index - 1];
    let right = &keys[index];
    let is_uniform_handles = left.tangent_out.is_none() && right.tangent_in.is_none();
    let out_dx = if is_uniform_handles {
        span / 3.0
    } else {
        compute_handle_dx(keys, index - 1, true, span)
    };
    let in_dx = if is_uniform_handles {
        -span / 3.0
    } else {
        compute_handle_dx(keys, index, false, span)
    };
    let param = if is_uniform_handles {
        factor
    } else {
        solve_bezier_x(out_dx / span, 1.0 + in_dx / span, factor)
    };
    let inv = 1.0 - param;
    let weights = [
        inv * inv * inv,
        3.0 * inv * inv * param,
        3.0 * inv * param * param,
        param * param * param,
    ];
    let compute_component = |component: usize| {
        let p0 = left.value[component];
        let p3 = right.value.get(component).copied().unwrap_or(p0);
        let p1 = p0 + compute_handle_dy(keys, index - 1, true, out_dx, component);
        let p2 = p3 + compute_handle_dy(keys, index, false, in_dx, component);
        weights[0] * p0 + weights[1] * p1 + weights[2] * p2 + weights[3] * p3
    };
    if left.value.len() == 1 {
        return Value::Number(compute_component(0));
    }
    let components: Vec<f64> = (0..left.value.len()).map(compute_component).collect();
    build_value_from_slice(&components)
}

pub(crate) fn find_timeline_curve(keyframes: &[Keyframe]) -> Option<TimelineCurve> {
    let values: Vec<Value> = keyframes
        .iter()
        .filter_map(|frame| frame.value.get("value").and_then(find_value_from_json))
        .collect();
    if values.len() != keyframes.len() || values.is_empty() {
        return None;
    }
    let has_discrete = values
        .iter()
        .any(|value| matches!(value, Value::Bool(_) | Value::Text(_)));
    let discrete = has_discrete.then(|| values.clone());
    let keys = keyframes
        .iter()
        .zip(&values)
        .map(|(frame, value)| Key {
            position: f64::from(frame.time),
            value: value.to_components(),
            interp: match frame.interpolation.as_deref() {
                Some("step") => Interp::Step,
                Some("spline") => Interp::Spline,
                _ => Interp::Linear,
            },
            tangent_in: build_tangent_handle(frame.tangent_in.as_ref()),
            tangent_out: build_tangent_handle(frame.tangent_out.as_ref()),
        })
        .collect();
    Some(TimelineCurve { keys, discrete })
}

impl TimelineCurve {
    pub(crate) fn sample(&self, at: Duration) -> Value {
        let seconds = at.as_secs_f64();
        let index = self.keys.partition_point(|key| key.position <= seconds);
        if let Some(discrete) = &self.discrete {
            return discrete[index.saturating_sub(1)].clone();
        }
        if index == 0 {
            return build_value_from_slice(&self.keys[0].value);
        }
        if index == self.keys.len() {
            return build_value_from_slice(&self.keys[index - 1].value);
        }
        let left = &self.keys[index - 1];
        let right = &self.keys[index];
        let span = right.position - left.position;
        if span <= 0.0 || left.interp == Interp::Step {
            return build_value_from_slice(&left.value);
        }
        let factor = (seconds - left.position) / span;
        if left.interp == Interp::Linear {
            return sample_linear(&left.value, &right.value, factor);
        }
        sample_spline(&self.keys, index, span, factor)
    }
}
