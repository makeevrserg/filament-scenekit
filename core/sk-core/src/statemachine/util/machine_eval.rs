use crate::binding::model::Bindings;
use crate::expr::util::eval_expr;
use crate::statemachine::model::{
    ChannelValue, CurrentLayerState, FadeCurve, FadeSource, LayerState, LayerStateMachine, Machine,
    StateRuntime,
};
use crate::timeline::model::Clip;
use crate::value::model::Value;
use std::collections::HashMap;
use std::ops::Mul as _;
use std::time::Duration;

fn compute_cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, target_x: f64) -> f64 {
    let evaluate = |p1: f64, p2: f64, param: f64| {
        let inv = 1.0 - param;
        3.0 * inv * inv * param * p1 + 3.0 * inv * param * param * p2 + param * param * param
    };
    let mut low = 0.0_f64;
    let mut high = 1.0_f64;
    for _ in 0..60 {
        let mid = 0.5 * (low + high);
        if evaluate(x1, x2, mid) < target_x {
            low = mid;
        } else {
            high = mid;
        }
    }
    evaluate(y1, y2, 0.5 * (low + high))
}

fn mix_values(left: &Value, right: &Value, weight: f64) -> Value {
    match (left, right) {
        (Value::Number(start), Value::Number(end)) => Value::Number(start + (end - start) * weight),
        (Value::Vector(start), Value::Vector(end)) => Value::Vector(
            start
                .iter()
                .zip(end)
                .map(|(from, to)| from + (to - from) * weight)
                .collect(),
        ),
        _ => {
            if weight < 0.5 {
                left.clone()
            } else {
                right.clone()
            }
        }
    }
}

fn sample_state(
    clips: &[Clip],
    state: &StateRuntime,
    raw_elapsed: Duration,
    bindings: &Bindings,
) -> Vec<ChannelValue> {
    let Some(clip) = state.clip.map(|clip_index| &clips[clip_index]) else {
        return Vec::new();
    };
    let sample_at = match &state.time_source {
        Some(expr) => {
            let factor = eval_expr(expr, &|name| bindings.find_var(name))
                .map_or(0.0, |value| value.to_number());
            let duration_secs = clip.duration.as_secs_f64();
            let clamped = factor.mul(duration_secs).clamp(0.0, duration_secs.max(0.0));
            Duration::try_from_secs_f64(clamped).unwrap_or(Duration::ZERO)
        }
        None => state
            .loop_mode
            .compute_local_time(raw_elapsed, clip.duration),
    };
    clip.tracks
        .iter()
        .map(|track| ChannelValue {
            channel: track.channel,
            value: track.curve.sample(sample_at),
        })
        .collect()
}

pub(crate) fn evaluate_layer_output(
    clips: &[Clip],
    layer: &LayerStateMachine,
    bindings: &Bindings,
    below: Option<&[Option<Value>]>,
) -> Vec<ChannelValue> {
    let target = sample_state(clips, &layer.states[layer.current], layer.elapsed, bindings);
    let Some(fade) = &layer.fade else {
        return target;
    };
    let duration_secs = fade.duration.as_secs_f64();
    let ratio = if duration_secs > 0.0 {
        (fade.elapsed.as_secs_f64() / duration_secs).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let weight = match fade.curve {
        FadeCurve::Linear => ratio,
        FadeCurve::Cubic => compute_cubic_bezier(0.42, 0.0, 0.58, 1.0, ratio),
        FadeCurve::Hold => 0.0,
    };
    let source: HashMap<usize, Value> = match &fade.source {
        FadeSource::Live { state, elapsed, .. } => {
            sample_state(clips, &layer.states[*state], *elapsed, bindings)
                .into_iter()
                .map(|entry| (entry.channel, entry.value))
                .collect()
        }
        FadeSource::Snapshot(values) => values.clone(),
    };
    let mut out: Vec<ChannelValue> = target
        .iter()
        .map(|entry| match source.get(&entry.channel) {
            Some(previous) => ChannelValue {
                channel: entry.channel,
                value: mix_values(previous, &entry.value, weight),
            },
            None => entry.clone(),
        })
        .collect();
    let Some(below) = below else {
        return out;
    };
    for (&channel, previous) in &source {
        let missing = target.iter().all(|entry| entry.channel != channel);
        if missing && let Some(Some(rest)) = below.get(channel) {
            out.push(ChannelValue {
                channel,
                value: mix_values(previous, rest, weight),
            });
        }
    }
    out
}

pub(crate) fn apply_machine_pose(
    machine: &Machine,
    bindings: &Bindings,
    doc: &mut [Option<Value>],
) {
    for layer in machine.layers.iter().filter(|item| !item.states.is_empty()) {
        let outputs = evaluate_layer_output(&machine.clips, layer, bindings, Some(&*doc));
        for entry in outputs {
            doc[entry.channel] = Some(entry.value);
        }
    }
}

pub(crate) fn take_machine_resets(machine: &mut Machine) -> Vec<ChannelValue> {
    std::mem::take(&mut machine.resets)
}

pub(crate) fn select_current_layer_states(
    machine: &Machine,
) -> impl Iterator<Item = CurrentLayerState<'_>> {
    machine.layers.iter().filter_map(|layer| {
        Some(CurrentLayerState {
            layer: &layer.id,
            state: &layer.states.get(layer.current)?.id,
        })
    })
}

pub(crate) fn collect_layer_states(machine: &Machine) -> Vec<LayerState> {
    select_current_layer_states(machine)
        .map(|entry| LayerState {
            layer: entry.layer.to_string(),
            state: entry.state.to_string(),
        })
        .collect()
}
