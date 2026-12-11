use std::collections::HashMap;
use std::sync::Arc;

use crate::bindings::{Bindings, typed};
use crate::expr::{self, Expr};
use crate::manifest::{Action, Condition, Manifest, Transition};
use crate::timeline::{Channels, Clip, LoopMode};
use crate::value::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct SceneEvent {
    pub name: String,
}

pub struct CurrentLayerState<'a> {
    pub layer: &'a str,
    pub state: &'a str,
}

#[derive(Clone)]
pub(crate) struct Machine {
    clips: Arc<[Clip]>,
    layers: Vec<LayerRt>,
    resets: Vec<(usize, Value)>,
}

#[derive(Clone)]
struct StateRt {
    id: String,
    clip: Option<usize>,
    speed: f64,
    loop_mode: LoopMode,
    time_source: Option<Expr>,
    on_enter: Vec<Action>,
}

#[derive(Clone)]
enum Cond {
    Fired(String),
    Compare(String, String, Option<Value>),
    Expr(Option<Expr>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Curve {
    Linear,
    Cubic,
    Hold,
}

#[derive(Clone)]
enum Exit {
    Seconds(f64),
    Fraction(f64),
    End,
}

#[derive(Clone)]
struct TransRt {
    from: usize,
    to: usize,
    conds: Vec<Cond>,
    exit: Option<Exit>,
    duration: f64,
    pause: bool,
    curve: Curve,
    actions: Vec<Action>,
}

#[derive(Clone)]
enum Source {
    Live { state: usize, time: f64, pause: bool },
    Snapshot(HashMap<usize, Value>),
}

#[derive(Clone)]
struct Fade {
    source: Source,
    elapsed: f64,
    duration: f64,
    curve: Curve,
}

#[derive(Clone)]
struct LayerRt {
    id: String,
    states: Vec<StateRt>,
    transitions: Vec<TransRt>,
    armed: Vec<bool>,
    pending: Vec<bool>,
    current: usize,
    time: f64,
    fade: Option<Fade>,
}

impl Machine {
    pub(crate) fn new(manifest: &Manifest, channels: &mut Channels, events: &mut Vec<SceneEvent>) -> Self {
        let mut clips = Vec::new();
        let mut clip_index: HashMap<&str, usize> = HashMap::new();
        let mut clip_of = |id: &str, channels: &mut Channels| -> Option<usize> {
            if let Some(&i) = clip_index.get(id) {
                return Some(i);
            }
            let timeline = manifest.timelines.iter().find(|t| t.id == id)?;
            clips.push(Clip::new(timeline, channels));
            clip_index.insert(timeline.id.as_str(), clips.len() - 1);
            Some(clips.len() - 1)
        };
        let mut layers = Vec::new();
        for layer in manifest.scene.state_machines.iter().flat_map(|m| &m.layers) {
            let states: Vec<StateRt> = layer
                .states
                .iter()
                .map(|s| StateRt {
                    id: s.id.clone(),
                    clip: s.clip_ref.as_deref().and_then(|id| clip_of(id, channels)),
                    speed: s.speed as f64,
                    loop_mode: LoopMode::parse(&s.loop_mode),
                    time_source: s
                        .time_source
                        .as_ref()
                        .filter(|t| t.kind == "expression" && !t.ast.is_empty())
                        .and_then(|t| expr::parse(&t.ast).ok()),
                    on_enter: s.on_enter.clone(),
                })
                .collect();
            let find = |id: &str| states.iter().position(|s| s.id == id);
            let transitions: Vec<TransRt> =
                layer.transitions.iter().filter_map(|t| Some(transition(t, find(&t.from)?, find(&t.to)?))).collect();
            let current = find(&layer.initial_state_id).unwrap_or(0);
            if let Some(state) = states.get(current) {
                report(&state.on_enter, events);
            }
            layers.push(LayerRt {
                id: layer.id.clone(),
                armed: vec![false; transitions.len()],
                pending: vec![false; transitions.len()],
                states,
                transitions,
                current,
                time: 0.0,
                fade: None,
            });
        }
        Self { clips: clips.into(), layers, resets: Vec::new() }
    }

    pub(crate) fn step(&mut self, dt: f64, bindings: &mut Bindings, events: &mut Vec<SceneEvent>) {
        for layer in &mut self.layers {
            if layer.states.is_empty() {
                continue;
            }
            let clips = &self.clips;
            let span = |state: &StateRt| state.clip.map_or(0.0, |c| clips[c].duration_ms);
            let mut done = false;
            if let Some(fade) = &mut layer.fade {
                fade.elapsed += dt;
                if let Source::Live { state, time, pause } = &mut fade.source
                    && !*pause
                {
                    let source = &layer.states[*state];
                    advance(time, dt * source.speed, span(source), source.loop_mode);
                }
                done = fade.elapsed >= fade.duration;
            }
            if done {
                layer.fade = None;
            }
            let state = &layer.states[layer.current];
            let duration = span(state);
            let previous_local = state.loop_mode.local(layer.time, duration);
            let wrapped = advance(&mut layer.time, dt * state.speed, duration, state.loop_mode);
            let local = state.loop_mode.local(layer.time, duration);
            let ended = wrapped || (state.loop_mode == LoopMode::Once && local >= duration);
            let fading = layer.fade.is_some();
            let mut fire = None;
            for (i, t) in layer.transitions.iter().enumerate() {
                if t.from != layer.current {
                    continue;
                }
                let triggers = t.triggers_fired(bindings);
                let rest = t.holds(bindings);
                let reached = match &t.exit {
                    None => true,
                    Some(Exit::End) if fading => {
                        if ended && rest && triggers {
                            layer.pending[i] = true;
                        }
                        false
                    }
                    Some(Exit::End) => ended || layer.pending[i],
                    Some(e) if fading && !e.immediate() => false,
                    Some(e) => e.reached(local, previous_local, wrapped, duration),
                };
                if triggers && !reached {
                    layer.armed[i] = true;
                }
                if reached && rest && (triggers || layer.armed[i]) {
                    fire = Some(i);
                    break;
                }
            }
            let Some(i) = fire else { continue };
            let t = &layer.transitions[i];
            let carry = t.exit.as_ref().map_or(0.0, |e| e.overshoot(local, wrapped, duration));
            let leaving = &layer.states[layer.current];
            if let Some(clip) = leaving.clip.map(|c| &self.clips[c]) {
                self.resets.extend(clip.tracks.iter().map(|(ch, curve)| (*ch, curve.sample(0.0))));
            }
            for action in &t.actions {
                run(action, bindings, events);
            }
            let leaving = &layer.states[layer.current];
            let end_clip = leaving.clip.filter(|_| t.pause && wrapped && leaving.time_source.is_none() && matches!(t.exit, Some(Exit::End)));
            let source = if layer.fade.is_some() {
                Source::Snapshot(output(&self.clips, layer, bindings, None).into_iter().collect())
            } else if let Some(clip) = end_clip.map(|c| &self.clips[c]) {
                Source::Snapshot(clip.tracks.iter().map(|(ch, curve)| (*ch, curve.sample(clip.duration))).collect())
            } else {
                Source::Live { state: layer.current, time: layer.time, pause: t.pause }
            };
            layer.fade = (t.duration > 0.0).then_some(Fade { source, elapsed: 0.0, duration: t.duration * 1000.0, curve: t.curve });
            layer.current = t.to;
            layer.time = carry;
            layer.armed.iter_mut().for_each(|a| *a = false);
            layer.pending.iter_mut().for_each(|p| *p = false);
            report(&layer.states[layer.current].on_enter, events);
        }
    }

    pub(crate) fn pose(&self, bindings: &Bindings, doc: &mut [Option<Value>]) {
        for layer in self.layers.iter().filter(|l| !l.states.is_empty()) {
            for (ch, v) in output(&self.clips, layer, bindings, Some(&*doc)) {
                doc[ch] = Some(v);
            }
        }
    }

    pub(crate) fn take_resets(&mut self) -> Vec<(usize, Value)> {
        std::mem::take(&mut self.resets)
    }

    pub(crate) fn current_states(&self) -> impl Iterator<Item = CurrentLayerState<'_>> {
        self.layers.iter().filter_map(|layer| Some(CurrentLayerState { layer: &layer.id, state: &layer.states.get(layer.current)?.id }))
    }

    pub(crate) fn states(&self) -> Vec<(String, String)> {
        self.current_states().map(|entry| (entry.layer.to_string(), entry.state.to_string())).collect()
    }
}

fn output(clips: &[Clip], layer: &LayerRt, bindings: &Bindings, below: Option<&[Option<Value>]>) -> Vec<(usize, Value)> {
    let target = sample(clips, &layer.states[layer.current], layer.time, bindings);
    let Some(fade) = &layer.fade else { return target };
    let u = (fade.elapsed / fade.duration).clamp(0.0, 1.0);
    let w = match fade.curve {
        Curve::Linear => u,
        Curve::Cubic => cubic_bezier(0.42, 0.0, 0.58, 1.0, u),
        Curve::Hold => 0.0,
    };
    let source: HashMap<usize, Value> = match &fade.source {
        Source::Live { state, time, .. } => sample(clips, &layer.states[*state], *time, bindings).into_iter().collect(),
        Source::Snapshot(values) => values.clone(),
    };
    let mut out: Vec<(usize, Value)> = target
        .iter()
        .map(|(ch, b)| match source.get(ch) {
            Some(a) => (*ch, mix(a, b, w)),
            None => (*ch, b.clone()),
        })
        .collect();
    if let Some(below) = below {
        for (ch, a) in &source {
            if target.iter().all(|(t, _)| t != ch)
                && let Some(Some(rest)) = below.get(*ch)
            {
                out.push((*ch, mix(a, rest, w)));
            }
        }
    }
    out
}

fn sample(clips: &[Clip], state: &StateRt, raw: f64, bindings: &Bindings) -> Vec<(usize, Value)> {
    let Some(clip) = state.clip.map(|c| &clips[c]) else { return Vec::new() };
    let t = match &state.time_source {
        Some(e) => {
            let v = expr::eval(e, &|name| bindings.var(name)).map_or(0.0, |v| v.number());
            (v * clip.duration).clamp(0.0, clip.duration.max(0.0))
        }
        None => state.loop_mode.local(raw, clip.duration_ms) / 1000.0,
    };
    clip.tracks.iter().map(|(ch, curve)| (*ch, curve.sample(t))).collect()
}

fn transition(t: &Transition, from: usize, to: usize) -> TransRt {
    let exit = match &t.exit_time {
        Some(e) if e.kind == "percent" && e.value == 1.0 => Some(Exit::End),
        Some(e) if e.kind == "percent" => Some(Exit::Fraction(e.value as f64)),
        Some(e) => Some(Exit::Seconds((e.value / 1000.0) as f64)),
        None if t.when.is_empty() => Some(Exit::End),
        None => None,
    };
    TransRt {
        from,
        to,
        conds: t.when.iter().map(condition).collect(),
        exit,
        duration: t.duration_ms as f64 / 1000.0,
        pause: t.pause_when_exiting,
        curve: match t.interpolation.as_str() {
            "cubic" => Curve::Cubic,
            "hold" => Curve::Hold,
            _ => Curve::Linear,
        },
        actions: t.actions.clone(),
    }
}

fn condition(c: &Condition) -> Cond {
    match c.kind.as_str() {
        "fired" => Cond::Fired(c.binding_id.clone()),
        "expression" => Cond::Expr(expr::parse(&c.ast).ok()),
        _ => Cond::Compare(c.binding_id.clone(), c.op.clone(), typed(&c.value)),
    }
}

fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, x: f64) -> f64 {
    let curve = |p1: f64, p2: f64, s: f64| 3.0 * (1.0 - s).powi(2) * s * p1 + 3.0 * (1.0 - s) * s * s * p2 + s.powi(3);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if curve(x1, x2, mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    curve(y1, y2, 0.5 * (lo + hi))
}

impl Exit {
    fn overshoot(&self, local: f64, wrapped: bool, duration: f64) -> f64 {
        let at = match self {
            Exit::Seconds(s) => s * 1000.0,
            Exit::Fraction(f) => f * duration,
            Exit::End => return 0.0,
        };
        let over = if wrapped && local < at { local + duration - at } else { local - at };
        over.max(0.0)
    }

    fn immediate(&self) -> bool {
        matches!(self, Exit::Seconds(v) | Exit::Fraction(v) if *v <= 0.0)
    }

    fn reached(&self, local: f64, previous_local: f64, wrapped: bool, duration: f64) -> bool {
        let at = match self {
            Exit::Seconds(s) => s * 1000.0,
            Exit::Fraction(f) => f * duration,
            Exit::End => return wrapped || local >= duration,
        };
        local >= at || (wrapped && at < duration && previous_local < at)
    }
}

impl TransRt {
    fn triggers_fired(&self, bindings: &Bindings) -> bool {
        self.conds.iter().all(|c| match c {
            Cond::Fired(id) => bindings.fired(id),
            _ => true,
        })
    }

    fn holds(&self, bindings: &Bindings) -> bool {
        self.conds.iter().all(|c| match c {
            Cond::Fired(_) => true,
            Cond::Expr(e) => e.as_ref().and_then(|e| expr::eval(e, &|name| bindings.var(name)).ok()).is_some_and(|v| v.truthy()),
            Cond::Compare(id, op, value) => {
                let (Some(a), Some(b)) = (bindings.get(id), value.as_ref()) else { return false };
                match op.as_str() {
                    "eq" => a.loose_eq(b),
                    "ne" => !a.loose_eq(b),
                    "gt" => a.number() > b.number(),
                    "gte" => a.number() >= b.number(),
                    "lt" => a.number() < b.number(),
                    "lte" => a.number() <= b.number(),
                    _ => false,
                }
            }
        })
    }
}

fn run(action: &Action, bindings: &mut Bindings, events: &mut Vec<SceneEvent>) {
    match action.kind.as_str() {
        "viewModelChange" => {
            if let Some(v) = typed(&action.value) {
                bindings.write(&action.binding_id, v);
            }
        }
        "fireTrigger" => {
            let _ = bindings.fire(&action.binding_id);
        }
        "reportEvent" => events.push(SceneEvent { name: action.event_id.clone() }),
        _ => {}
    }
}

fn report(actions: &[Action], events: &mut Vec<SceneEvent>) {
    for action in actions.iter().filter(|a| a.kind == "reportEvent") {
        events.push(SceneEvent { name: action.event_id.clone() });
    }
}

fn mix(a: &Value, b: &Value, w: f64) -> Value {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => Value::Number(x + (y - x) * w),
        (Value::Vector(x), Value::Vector(y)) => Value::Vector(x.iter().zip(y).map(|(p, q)| p + (q - p) * w).collect()),
        _ => {
            if w < 0.5 {
                a.clone()
            } else {
                b.clone()
            }
        }
    }
}

fn advance(time: &mut f64, delta: f64, duration: f64, mode: LoopMode) -> bool {
    let before = *time;
    let mut t = (before + delta).max(0.0);
    let mut wrapped = false;
    if duration > 0.0 {
        match mode {
            LoopMode::Loop => {
                while t >= duration {
                    t -= duration;
                    wrapped = true;
                }
            }
            LoopMode::PingPong => {
                wrapped = before < duration && t >= duration;
                while t >= 2.0 * duration {
                    t -= 2.0 * duration;
                    wrapped = true;
                }
            }
            LoopMode::Once => t = t.min(duration),
        }
    }
    *time = t;
    wrapped
}
