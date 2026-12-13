use crate::binding::model::Bindings;
use crate::binding::util::find_typed_value;
use crate::expr::util::eval_expr;
use crate::manifest::model::Action;
use crate::statemachine::model::{
    ChannelValue, ExitTrigger, Fade, FadeSource, LayerStateMachine, Machine, SceneEvent,
    StateRuntime, StepProgress, TransitionCondition, TransitionRuntime,
};
use crate::statemachine::util::{evaluate_layer_output, report_enter_events};
use crate::timeline::model::{Clip, LoopMode};
use crate::value::util::is_loosely_equal;
use std::ops::Add as _;
use std::time::Duration;

fn resolve_state_duration(clips: &[Clip], state: &StateRuntime) -> Duration {
    state
        .clip
        .map_or(Duration::ZERO, |clip_index| clips[clip_index].duration)
}

fn advance_duration(
    elapsed: &mut Duration,
    dt: Duration,
    speed: f64,
    duration: Duration,
    mode: LoopMode,
) -> bool {
    let before = *elapsed;
    let delta_secs = dt.as_secs_f64() * speed;
    let raw_secs = before.as_secs_f64().add(delta_secs).max(0.0);
    let mut current = Duration::try_from_secs_f64(raw_secs).unwrap_or(Duration::ZERO);
    let mut wrapped = false;
    if !duration.is_zero() {
        match mode {
            LoopMode::Loop => {
                while current >= duration {
                    current = current.saturating_sub(duration);
                    wrapped = true;
                }
            }
            LoopMode::PingPong => {
                wrapped = before < duration && current >= duration;
                let cycle = duration.saturating_mul(2);
                while current >= cycle {
                    current = current.saturating_sub(cycle);
                    wrapped = true;
                }
            }
            LoopMode::Once => current = current.min(duration),
        }
    }
    *elapsed = current;
    wrapped
}

fn is_exit_immediate(exit: &ExitTrigger) -> bool {
    match exit {
        ExitTrigger::At(at) => at.is_zero(),
        ExitTrigger::Fraction(fraction) => *fraction <= 0.0,
        ExitTrigger::End => false,
    }
}

fn resolve_exit_target(exit: &ExitTrigger, duration: Duration) -> Option<Duration> {
    match exit {
        ExitTrigger::At(at) => Some(*at),
        ExitTrigger::Fraction(fraction) => {
            let secs = fraction * duration.as_secs_f64();
            Some(Duration::try_from_secs_f64(secs).unwrap_or(Duration::ZERO))
        }
        ExitTrigger::End => None,
    }
}

fn is_exit_reached(exit: &ExitTrigger, progress: StepProgress) -> bool {
    let Some(target) = resolve_exit_target(exit, progress.duration) else {
        return progress.wrapped || progress.local >= progress.duration;
    };
    let in_span = target < progress.duration;
    let past_prev = progress.previous_local < target;
    let crossed = progress.wrapped && in_span && past_prev;
    progress.local >= target || crossed
}

fn compute_exit_overshoot(exit: &ExitTrigger, progress: StepProgress) -> Duration {
    let Some(target) = resolve_exit_target(exit, progress.duration) else {
        return Duration::ZERO;
    };
    if progress.wrapped && progress.local < target {
        progress
            .local
            .saturating_add(progress.duration)
            .saturating_sub(target)
    } else {
        progress.local.saturating_sub(target)
    }
}

fn is_triggers_fired(transition: &TransitionRuntime, bindings: &Bindings) -> bool {
    transition
        .conditions
        .iter()
        .all(|condition| match condition {
            TransitionCondition::Fired(id) => bindings.is_fired(id),
            _ => true,
        })
}

fn is_condition_held(condition: &TransitionCondition, bindings: &Bindings) -> bool {
    match condition {
        TransitionCondition::Fired(_) => true,
        TransitionCondition::Expr(expr) => expr
            .as_ref()
            .and_then(|parsed| eval_expr(parsed, &|name| bindings.find_var(name)).ok())
            .is_some_and(|value| value.is_truthy()),
        TransitionCondition::Compare {
            binding_id,
            op,
            value,
        } => {
            let (Some(actual), Some(expected)) = (bindings.find_value(binding_id), value.as_ref())
            else {
                return false;
            };
            match op.as_str() {
                "eq" => is_loosely_equal(&actual, expected),
                "ne" => !is_loosely_equal(&actual, expected),
                "gt" => actual.to_number() > expected.to_number(),
                "gte" => actual.to_number() >= expected.to_number(),
                "lt" => actual.to_number() < expected.to_number(),
                "lte" => actual.to_number() <= expected.to_number(),
                _ => false,
            }
        }
    }
}

fn is_conditions_held(transition: &TransitionRuntime, bindings: &Bindings) -> bool {
    transition
        .conditions
        .iter()
        .all(|condition| is_condition_held(condition, bindings))
}

fn run_action(action: &Action, bindings: &mut Bindings, events: &mut Vec<SceneEvent>) {
    match action.kind.as_str() {
        "viewModelChange" => {
            if let Some(value) = find_typed_value(&action.value) {
                bindings.write(&action.binding_id, value);
            }
        }
        "fireTrigger" => bindings.trigger(&action.binding_id),
        "reportEvent" => events.push(SceneEvent {
            name: action.event_id.clone(),
        }),
        _ => {}
    }
}

fn advance_layer_fade(clips: &[Clip], layer: &mut LayerStateMachine, dt: Duration) {
    let Some(fade) = &mut layer.fade else {
        return;
    };
    fade.elapsed = fade.elapsed.saturating_add(dt);
    if let FadeSource::Live {
        state,
        elapsed,
        pause,
    } = &mut fade.source
        && !*pause
    {
        let source = &layer.states[*state];
        let span = resolve_state_duration(clips, source);
        advance_duration(elapsed, dt, source.speed, span, source.loop_mode);
    }
    if fade.elapsed >= fade.duration {
        layer.fade = None;
    }
}

fn is_transition_exit_reached(
    exit: Option<&ExitTrigger>,
    fading: bool,
    triggers_and_rest: bool,
    pending: &mut bool,
    progress: StepProgress,
) -> bool {
    match exit {
        None => true,
        Some(ExitTrigger::End) if fading => {
            if progress.ended && triggers_and_rest {
                *pending = true;
            }
            false
        }
        Some(ExitTrigger::End) => progress.ended || *pending,
        Some(trigger) if fading && !is_exit_immediate(trigger) => false,
        Some(trigger) => is_exit_reached(trigger, progress),
    }
}

fn find_fired_transition(
    layer: &mut LayerStateMachine,
    bindings: &Bindings,
    progress: StepProgress,
) -> Option<usize> {
    let fading = layer.fade.is_some();
    for index in 0..layer.transitions.len() {
        let transition = &layer.transitions[index];
        if transition.from != layer.current {
            continue;
        }
        let triggers = is_triggers_fired(transition, bindings);
        let rest = is_conditions_held(transition, bindings);
        let reached = is_transition_exit_reached(
            transition.exit.as_ref(),
            fading,
            rest && triggers,
            &mut layer.pending[index],
            progress,
        );
        if triggers && !reached {
            layer.armed[index] = true;
        }
        if reached && rest && (triggers || layer.armed[index]) {
            return Some(index);
        }
    }
    None
}

fn build_fade_source(
    clips: &[Clip],
    layer: &LayerStateMachine,
    transition: &TransitionRuntime,
    wrapped: bool,
    bindings: &Bindings,
) -> FadeSource {
    if layer.fade.is_some() {
        let snapshot = evaluate_layer_output(clips, layer, bindings, None)
            .into_iter()
            .map(|entry| (entry.channel, entry.value))
            .collect();
        return FadeSource::Snapshot(snapshot);
    }
    let leaving = &layer.states[layer.current];
    let is_end_pause = transition.pause
        && wrapped
        && leaving.time_source.is_none()
        && matches!(transition.exit, Some(ExitTrigger::End));
    let end_clip = leaving.clip.filter(|_| is_end_pause);
    if let Some(clip) = end_clip.map(|clip_index| &clips[clip_index]) {
        let snapshot = clip
            .tracks
            .iter()
            .map(|track| (track.channel, track.curve.sample(clip.duration)))
            .collect();
        return FadeSource::Snapshot(snapshot);
    }
    FadeSource::Live {
        state: layer.current,
        elapsed: layer.elapsed,
        pause: transition.pause,
    }
}

fn apply_layer_transition(
    clips: &[Clip],
    layer: &mut LayerStateMachine,
    resets: &mut Vec<ChannelValue>,
    transition_index: usize,
    progress: StepProgress,
    bindings: &mut Bindings,
    events: &mut Vec<SceneEvent>,
) {
    let transition = &layer.transitions[transition_index];
    let carry = transition.exit.as_ref().map_or(Duration::ZERO, |exit| {
        compute_exit_overshoot(exit, progress)
    });
    let leaving = &layer.states[layer.current];
    if let Some(clip) = leaving.clip.map(|clip_index| &clips[clip_index]) {
        resets.extend(clip.tracks.iter().map(|track| ChannelValue {
            channel: track.channel,
            value: track.curve.sample(Duration::ZERO),
        }));
    }
    for action in &transition.actions {
        run_action(action, bindings, events);
    }
    let source = build_fade_source(clips, layer, transition, progress.wrapped, bindings);
    let next_fade = (!transition.duration.is_zero()).then_some(Fade {
        source,
        elapsed: Duration::ZERO,
        duration: transition.duration,
        curve: transition.curve,
    });
    let next_state = transition.to;
    layer.fade = next_fade;
    layer.current = next_state;
    layer.elapsed = carry;
    layer.armed.fill(false);
    layer.pending.fill(false);
    report_enter_events(&layer.states[layer.current].on_enter, events);
}

fn step_layer(
    clips: &[Clip],
    layer: &mut LayerStateMachine,
    resets: &mut Vec<ChannelValue>,
    dt: Duration,
    bindings: &mut Bindings,
    events: &mut Vec<SceneEvent>,
) {
    if layer.states.is_empty() {
        return;
    }
    advance_layer_fade(clips, layer, dt);
    let state = &layer.states[layer.current];
    let duration = resolve_state_duration(clips, state);
    let previous_local = state.loop_mode.compute_local_time(layer.elapsed, duration);
    let wrapped = advance_duration(
        &mut layer.elapsed,
        dt,
        state.speed,
        duration,
        state.loop_mode,
    );
    let local = state.loop_mode.compute_local_time(layer.elapsed, duration);
    let ended = wrapped || (state.loop_mode == LoopMode::Once && local >= duration);
    let progress = StepProgress {
        local,
        previous_local,
        duration,
        wrapped,
        ended,
    };
    let Some(transition_index) = find_fired_transition(layer, bindings, progress) else {
        return;
    };
    apply_layer_transition(
        clips,
        layer,
        resets,
        transition_index,
        progress,
        bindings,
        events,
    );
}

pub(crate) fn step_machine(
    machine: &mut Machine,
    dt: Duration,
    bindings: &mut Bindings,
    events: &mut Vec<SceneEvent>,
) {
    for layer in &mut machine.layers {
        step_layer(
            &machine.clips,
            layer,
            &mut machine.resets,
            dt,
            bindings,
            events,
        );
    }
}
