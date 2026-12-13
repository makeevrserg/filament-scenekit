use crate::binding::util::find_typed_value;
use crate::expr::util::parse_expr;
use crate::manifest::model::{Action, Condition, Layer, Manifest, State, Transition};
use crate::statemachine::model::{
    ExitTrigger, FadeCurve, LayerStateMachine, Machine, SceneEvent, StateRuntime,
    TransitionCondition, TransitionRuntime,
};
use crate::timeline::model::{Channels, Clip};
use crate::timeline::util::{build_clip, resolve_loop_mode};
use std::collections::HashMap;
use std::time::Duration;

fn build_condition(condition: &Condition) -> TransitionCondition {
    match condition.kind.as_str() {
        "fired" => TransitionCondition::Fired(condition.binding_id.clone()),
        "expression" => TransitionCondition::Expr(parse_expr(&condition.ast).ok()),
        _ => TransitionCondition::Compare {
            binding_id: condition.binding_id.clone(),
            op: condition.op.clone(),
            value: find_typed_value(&condition.value),
        },
    }
}

fn build_transition(transition: &Transition, from: usize, to: usize) -> TransitionRuntime {
    let exit = match &transition.exit_time {
        Some(exit_time) if exit_time.kind == "percent" && exit_time.value == 1.0 => {
            Some(ExitTrigger::End)
        }
        Some(exit_time) if exit_time.kind == "percent" => {
            Some(ExitTrigger::Fraction(f64::from(exit_time.value)))
        }
        Some(exit_time) => {
            let seconds = f64::from(exit_time.value) / 1000.0;
            let at = Duration::try_from_secs_f64(seconds).unwrap_or(Duration::ZERO);
            Some(ExitTrigger::At(at))
        }
        None if transition.when.is_empty() => Some(ExitTrigger::End),
        None => None,
    };
    let duration = Duration::try_from_secs_f64(f64::from(transition.duration_ms) / 1000.0)
        .unwrap_or(Duration::ZERO);
    let curve = match transition.interpolation.as_str() {
        "cubic" => FadeCurve::Cubic,
        "hold" => FadeCurve::Hold,
        _ => FadeCurve::Linear,
    };
    TransitionRuntime {
        from,
        to,
        conditions: transition.when.iter().map(build_condition).collect(),
        exit,
        duration,
        pause: transition.pause_when_exiting,
        curve,
        actions: transition.actions.clone(),
    }
}

fn find_or_insert_clip<'a>(
    manifest: &'a Manifest,
    channels: &mut Channels,
    clips: &mut Vec<Clip>,
    clip_index: &mut HashMap<&'a str, usize>,
    id: &str,
) -> Option<usize> {
    if let Some(&slot) = clip_index.get(id) {
        return Some(slot);
    }
    let timeline = manifest.timelines.iter().find(|entry| entry.id == id)?;
    let slot = clips.len();
    clips.push(build_clip(timeline, channels));
    clip_index.insert(timeline.id.as_str(), slot);
    Some(slot)
}

fn build_state_runtime<'a>(
    state: &State,
    manifest: &'a Manifest,
    channels: &mut Channels,
    clips: &mut Vec<Clip>,
    clip_index: &mut HashMap<&'a str, usize>,
) -> StateRuntime {
    let clip = state
        .clip_ref
        .as_deref()
        .and_then(|id| find_or_insert_clip(manifest, channels, clips, clip_index, id));
    let time_source = state
        .time_source
        .as_ref()
        .filter(|source| source.kind == "expression" && !source.ast.is_empty())
        .and_then(|source| parse_expr(&source.ast).ok());
    StateRuntime {
        id: state.id.clone(),
        clip,
        speed: f64::from(state.speed),
        loop_mode: resolve_loop_mode(&state.loop_mode),
        time_source,
        on_enter: state.on_enter.clone(),
    }
}

fn build_layer<'a>(
    layer: &Layer,
    manifest: &'a Manifest,
    channels: &mut Channels,
    clips: &mut Vec<Clip>,
    clip_index: &mut HashMap<&'a str, usize>,
    events: &mut Vec<SceneEvent>,
) -> LayerStateMachine {
    let states: Vec<StateRuntime> = layer
        .states
        .iter()
        .map(|state| build_state_runtime(state, manifest, channels, clips, clip_index))
        .collect();
    let find_state = |id: &str| states.iter().position(|state| state.id == id);
    let transitions: Vec<TransitionRuntime> = layer
        .transitions
        .iter()
        .filter_map(|item| {
            let from = find_state(&item.from)?;
            let to = find_state(&item.to)?;
            Some(build_transition(item, from, to))
        })
        .collect();
    let current = find_state(&layer.initial_state_id).unwrap_or(0);
    if let Some(state) = states.get(current) {
        report_enter_events(&state.on_enter, events);
    }
    LayerStateMachine {
        id: layer.id.clone(),
        armed: vec![false; transitions.len()],
        pending: vec![false; transitions.len()],
        states,
        transitions,
        current,
        elapsed: Duration::ZERO,
        fade: None,
    }
}

pub(crate) fn report_enter_events(actions: &[Action], events: &mut Vec<SceneEvent>) {
    for action in actions.iter().filter(|item| item.kind == "reportEvent") {
        events.push(SceneEvent {
            name: action.event_id.clone(),
        });
    }
}

pub(crate) fn build_machine(
    manifest: &Manifest,
    channels: &mut Channels,
    events: &mut Vec<SceneEvent>,
) -> Machine {
    let mut clips = Vec::new();
    let mut clip_index: HashMap<&str, usize> = HashMap::new();
    let mut layers = Vec::new();
    for layer in manifest
        .scene
        .state_machines
        .iter()
        .flat_map(|machine| &machine.layers)
    {
        layers.push(build_layer(
            layer,
            manifest,
            channels,
            &mut clips,
            &mut clip_index,
            events,
        ));
    }
    Machine {
        clips: clips.into(),
        layers,
        resets: Vec::new(),
    }
}
