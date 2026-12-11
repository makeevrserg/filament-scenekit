use std::collections::{HashMap, HashSet};

use serde_json::Value as Json;

use crate::manifest::{Distribution, EffectorParams, Keyframe, Manifest, Sections, Shape, Timeline};
use crate::math::{Quat, Vec3};
use crate::value::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Interp {
    Spline,
    Linear,
    Step,
}

struct Key {
    time: f64,
    value: Vec<f64>,
    interp: Interp,
    tangent_in: Option<(f64, Vec<f64>)>,
    tangent_out: Option<(f64, Vec<f64>)>,
}

pub(crate) struct Curve {
    keys: Vec<Key>,
    discrete: Option<Vec<Value>>,
}

impl Curve {
    fn new(keyframes: &[Keyframe]) -> Option<Self> {
        let values: Vec<Value> = keyframes.iter().filter_map(|k| k.value.get("value").and_then(Value::from_json)).collect();
        if values.len() != keyframes.len() || values.is_empty() {
            return None;
        }
        let discrete = values.iter().any(|v| matches!(v, Value::Bool(_) | Value::Text(_))).then(|| values.clone());
        let tangent = |t: &Option<crate::manifest::Tangent>| {
            t.as_ref().map(|t| (t.dt as f64, Value::from_json(&t.dv).map(|v| v.components()).unwrap_or_default()))
        };
        let keys = keyframes
            .iter()
            .zip(&values)
            .map(|(k, v)| Key {
                time: k.time as f64,
                value: v.components(),
                interp: match k.interpolation.as_deref() {
                    Some("step") => Interp::Step,
                    Some("spline") => Interp::Spline,
                    _ => Interp::Linear,
                },
                tangent_in: tangent(&k.tangent_in),
                tangent_out: tangent(&k.tangent_out),
            })
            .collect();
        Some(Self { keys, discrete })
    }

    pub(crate) fn sample(&self, t: f64) -> Value {
        let keys = &self.keys;
        let at = keys.partition_point(|k| k.time <= t);
        if let Some(discrete) = &self.discrete {
            return discrete[at.saturating_sub(1)].clone();
        }
        if at == 0 {
            return vector(&keys[0].value);
        }
        if at == keys.len() {
            return vector(&keys[at - 1].value);
        }
        let (a, b) = (&keys[at - 1], &keys[at]);
        let span = b.time - a.time;
        if span <= 0.0 || a.interp == Interp::Step {
            return vector(&a.value);
        }
        let u = (t - a.time) / span;
        if a.interp == Interp::Linear {
            return match (a.value.as_slice(), b.value.as_slice()) {
                ([x], [y, ..]) => Value::Number(x + (y - x) * u),
                _ => vector(&a.value.iter().zip(&b.value).map(|(x, y)| x + (y - x) * u).collect::<Vec<_>>()),
            };
        }
        let out_dt = self.compute_handle_dt(at - 1, true, span);
        let in_dt = self.compute_handle_dt(at, false, span);
        let x1 = out_dt / span;
        let x2 = 1.0 + in_dt / span;
        let s = solve_bezier_x(x1, x2, u);
        let w = [(1.0 - s).powi(3), 3.0 * (1.0 - s).powi(2) * s, 3.0 * (1.0 - s) * s * s, s.powi(3)];
        let component = |c: usize| {
            let (p0, p3) = (a.value[c], b.value.get(c).copied().unwrap_or(a.value[c]));
            let p1 = p0 + self.compute_handle_dv(at - 1, true, out_dt, c);
            let p2 = p3 + self.compute_handle_dv(at, false, in_dt, c);
            w[0] * p0 + w[1] * p1 + w[2] * p2 + w[3] * p3
        };
        if a.value.len() == 1 {
            return Value::Number(component(0));
        }
        vector(&(0..a.value.len()).map(component).collect::<Vec<f64>>())
    }

    fn compute_handle_dt(&self, i: usize, outgoing: bool, span: f64) -> f64 {
        let key = &self.keys[i];
        let picked = if outgoing { &key.tangent_out } else { &key.tangent_in };
        let sign = if outgoing { 1.0 } else { -1.0 };
        let dt = picked.as_ref().map_or(sign * span / 3.0, |(dt, _)| *dt);
        dt.clamp(-span, span)
    }

    fn compute_handle_dv(&self, i: usize, outgoing: bool, dt: f64, component: usize) -> f64 {
        let key = &self.keys[i];
        let picked = if outgoing { &key.tangent_out } else { &key.tangent_in };
        match picked {
            Some((_, dv)) => dv.get(component).copied().unwrap_or(0.0),
            None => self.compute_auto_slope(i, component) * dt,
        }
    }

    fn compute_auto_slope(&self, i: usize, component: usize) -> f64 {
        let keys = &self.keys;
        if i == 0 || i + 1 >= keys.len() {
            return 0.0;
        }
        let (p, n) = (&keys[i - 1], &keys[i + 1]);
        let span = n.time - p.time;
        match (p.value.get(component), n.value.get(component)) {
            (Some(a), Some(b)) if span > 0.0 => (b - a) / span,
            _ => 0.0,
        }
    }
}

fn vector(v: &[f64]) -> Value {
    if v.len() == 1 { Value::Number(v[0]) } else { Value::Vector(v.to_vec()) }
}

fn solve_bezier_x(x1: f64, x2: f64, x: f64) -> f64 {
    let bez = |s: f64| 3.0 * (1.0 - s).powi(2) * s * x1 + 3.0 * (1.0 - s) * s * s * x2 + s.powi(3);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if bez(mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopMode {
    Loop,
    Once,
    PingPong,
}

impl LoopMode {
    pub(crate) fn parse(text: &str) -> Self {
        match text {
            "oneShot" | "once" => LoopMode::Once,
            "pingPong" => LoopMode::PingPong,
            _ => LoopMode::Loop,
        }
    }

    pub(crate) fn local(self, t: f64, duration: f64) -> f64 {
        match self {
            LoopMode::PingPong if t > duration => 2.0 * duration - t,
            _ => t,
        }
    }
}

pub(crate) struct Clip {
    pub duration: f64,
    pub duration_ms: f64,
    pub tracks: Vec<(usize, Curve)>,
}

impl Clip {
    pub(crate) fn new(timeline: &Timeline, channels: &mut Channels) -> Self {
        let mut tracks = Vec::new();
        for object in &timeline.keyed_objects {
            for channel in &object.channels {
                let Some(curve) = Curve::new(&channel.keyframes) else { continue };
                tracks.push((channels.register(&object.target, &channel.property), curve));
            }
        }
        Self { duration: timeline.duration as f64, duration_ms: (timeline.duration * 1000.0) as f64, tracks }
    }
}

#[derive(Default)]
pub(crate) struct Channels {
    pub keys: Vec<(String, String)>,
    index: HashMap<(String, String), usize>,
}

impl Channels {
    pub(crate) fn register(&mut self, target: &str, property: &str) -> usize {
        let key = (target.trim_end_matches('/').to_string(), normalize(target, property));
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        self.keys.push(key.clone());
        self.index.insert(key, self.keys.len() - 1);
        self.keys.len() - 1
    }

    pub(crate) fn len(&self) -> usize {
        self.keys.len()
    }

    pub(crate) fn pointer(&self, i: usize) -> String {
        format!("{}/{}", self.keys[i].0, self.keys[i].1)
    }
}

fn normalize(target: &str, property: &str) -> String {
    if !target.starts_with("/node/") {
        return property.trim_start_matches('/').to_string();
    }
    let (head, axis) = match property.split_once(['.', '/']) {
        Some((h, a)) => (h, Some(a)),
        None => (property, None),
    };
    let axis = axis.map(|a| match a {
        "x" | "0" => "0",
        "y" | "1" => "1",
        "z" | "2" => "2",
        other => other,
    });
    match axis {
        Some(a) => format!("{head}/{a}"),
        None => head.to_string(),
    }
}

#[derive(Default)]
pub(crate) struct RawSections {
    sections: HashMap<String, Json>,
}

impl RawSections {
    pub(crate) fn from_spans(spans: &Sections, channels: &Channels) -> Result<Self, serde_json::Error> {
        let wanted: HashSet<&str> = channels.keys.iter().filter_map(|(target, _)| target.trim_start_matches('/').split('/').next()).collect();
        let mut sections = HashMap::new();
        for name in wanted {
            if let Some(span) = spans.span(name) {
                sections.insert(name.to_string(), serde_json::from_str(span.get())?);
            }
        }
        Ok(Self { sections })
    }

    fn find_section(&self, key: &str) -> Option<&Json> {
        self.sections.get(key)
    }
}

pub(crate) fn base_value(manifest: &Manifest, raw: &RawSections, target: &str, path: &str) -> Option<Value> {
    let mut segments = target.trim_start_matches('/').splitn(2, '/');
    let kind = segments.next()?;
    let id = segments.next().unwrap_or("");
    if kind == "node" {
        let node = manifest.nodes.iter().find(|n| n.uid == id)?;
        let (head, axis) = match path.split_once('/') {
            Some((h, a)) => (h, a.parse::<usize>().ok()),
            None => (path, None),
        };
        let vec = match head {
            "translation" => node.translation,
            "scale" => node.scale,
            "rotation" => node_euler(node),
            "visible" => return Some(Value::Bool(node.visible)),
            _ => return None,
        };
        return Some(match axis {
            Some(a) if a < 3 => Value::Number(vec[a] as f64),
            _ => Value::Vector(vec.iter().map(|v| *v as f64).collect()),
        });
    }
    if kind == "render_settings" {
        let mut node = &manifest.render_settings;
        let joined = if id.is_empty() { path.to_string() } else { format!("{id}/{path}") };
        for part in joined.split('/').filter(|p| !p.is_empty()) {
            node = node.get(camel(part).as_str()).or_else(|| node.get(part))?;
        }
        return Value::from_json(node);
    }
    let key = if kind == "datablocks" { "uid" } else { "id" };
    let entry = raw.find_section(kind)?.as_array()?.iter().find(|e| e.get(key).and_then(Json::as_str) == Some(id))?;
    let mut node = entry;
    for part in path.split('/').filter(|p| !p.is_empty()) {
        node = match node {
            Json::Array(items) => items.get(part.parse::<usize>().ok()?)?,
            other => other.get(part)?,
        };
    }
    Value::from_json(node)
}

fn camel(part: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in part.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn node_euler(node: &crate::manifest::Node) -> Vec3 {
    node.rotation_euler.unwrap_or_else(|| quat_to_euler_xyz(node.rotation))
}

pub(crate) fn apply(
    manifest: &mut Manifest,
    target: &str,
    path: &str,
    value: &Value,
    euler: &mut HashMap<usize, Vec3>,
    nodes: &HashMap<String, usize>,
) {
    let mut segments = target.trim_start_matches('/').splitn(2, '/');
    let (Some(kind), Some(id)) = (segments.next(), segments.next()) else { return };
    let number = value.number() as f32;
    match kind {
        "node" => {
            let Some(&n) = nodes.get(id) else { return };
            let (head, axis) = match path.split_once('/') {
                Some((h, a)) => (h, a.parse::<usize>().ok().filter(|&a| a < 3)),
                None => (path, None),
            };
            let comps = value.components();
            let node = &mut manifest.nodes[n];
            let write = |vec: &mut Vec3| match axis {
                Some(a) => vec[a] = number,
                None if comps.len() >= 3 => (0..3).for_each(|i| vec[i] = comps[i] as f32),
                None => *vec = [number; 3],
            };
            match head {
                "translation" => write(&mut node.translation),
                "scale" => write(&mut node.scale),
                "rotation" => {
                    let base = node_euler(node);
                    write(euler.entry(n).or_insert(base));
                }
                "visible" => node.visible = value.truthy(),
                _ => {}
            }
        }
        "effectors" => {
            if let Some(e) = manifest.effectors.iter_mut().find(|e| e.id == id) {
                set_effector(&mut e.params, path, number);
            }
        }
        "fields" => {
            if let Some(f) = manifest.fields.iter_mut().find(|f| f.id == id) {
                set_field(f, path, number);
            }
        }
        "generators" => {
            if let Some(g) = manifest.generators.iter_mut().find(|g| g.id == id && g.kind == "lsystem") {
                g.lsystem.set(path, value);
            } else if let Some(cloner) = manifest.generators.iter_mut().find(|g| g.id == id).and_then(|g| g.cloner.as_mut())
                && let Distribution::Grid(grid) = &mut cloner.distribution
                && let Some(axis) = path.strip_prefix("cloner/distribution/size/").and_then(|i| i.parse::<usize>().ok())
                && axis < 3
            {
                grid.size[axis] = number;
            }
        }
        _ => {}
    }
}

pub(crate) fn finish_rotations(manifest: &mut Manifest, euler: HashMap<usize, Vec3>) {
    for (n, angles) in euler {
        let node = &mut manifest.nodes[n];
        let q = euler_to_quat(angles, node.rotation_order.as_deref().unwrap_or("xyz"));
        node.rotation = [q.x, q.y, q.z, q.w];
    }
}

fn set_effector(params: &mut EffectorParams, path: &str, value: f32) {
    let path = path.strip_prefix("params/").unwrap_or(path);
    match params {
        EffectorParams::Plain(p) => set_plain(p, path, value),
        EffectorParams::Random(r) => match path {
            "noise/evolution" => r.noise.evolution = value,
            "noise/scale" => r.noise.scale = value,
            _ => set_plain(&mut r.plain, path, value),
        },
        EffectorParams::Attract(a) => match path {
            "strength" => a.strength = value,
            "spread" => a.spread = value,
            _ => {}
        },
        EffectorParams::PushApart(p) => match path {
            "strength" => p.strength = value,
            "distance" => p.distance = value,
            _ => {}
        },
        EffectorParams::Curl(c) => match path {
            "travel" => c.travel = value,
            "timeScale" => c.time_scale = value,
            "follow" => c.follow = value,
            "life" => c.life = value,
            "scale" => c.scale = value,
            _ => {}
        },
        EffectorParams::Unsupported => {}
    }
}

fn set_plain(p: &mut crate::manifest::Plain, path: &str, value: f32) {
    let indexed = |prefix: &str| path.strip_prefix(prefix).and_then(|i| i.parse::<usize>().ok()).filter(|&i| i < 3);
    if path == "strength" {
        p.strength = value;
    } else if path == "scale" {
        p.scale = value;
    } else if let Some(i) = indexed("position/") {
        p.position[i] = value;
    } else if let Some(i) = indexed("rotation/") {
        p.rotation[i] = value;
    }
}

fn set_field(field: &mut crate::manifest::Field, path: &str, value: f32) {
    let remap = &mut field.remap;
    match path {
        "remap/min" => remap.min = value,
        "remap/max" => remap.max = value,
        "remap/strength" => remap.strength = value,
        "remap/multiplier" => remap.multiplier = value,
        "remap/innerOffset" => remap.inner_offset = value,
        "shape/radius" => {
            if let Shape::Sphere(s) = &mut field.shape {
                s.radius = value;
            }
        }
        _ => {}
    }
}

pub(crate) fn euler_to_quat(angles: Vec3, order: &str) -> Quat {
    let axis = |c: char| match c {
        'x' | 'X' => Quat::from_axis_angle([1.0, 0.0, 0.0], angles[0]),
        'y' | 'Y' => Quat::from_axis_angle([0.0, 1.0, 0.0], angles[1]),
        _ => Quat::from_axis_angle([0.0, 0.0, 1.0], angles[2]),
    };
    let mut chars = order.chars();
    let (a, b, c) = (chars.next().unwrap_or('x'), chars.next().unwrap_or('y'), chars.next().unwrap_or('z'));
    axis(a).mul(axis(b)).mul(axis(c))
}

fn quat_to_euler_xyz(q: [f32; 4]) -> Vec3 {
    let [x, y, z, w] = q;
    let m02 = 2.0 * (x * z + y * w);
    let ey = m02.clamp(-1.0, 1.0).asin();
    if m02.abs() < 0.999_999 {
        let ex = (-2.0 * (y * z - x * w)).atan2(1.0 - 2.0 * (x * x + y * y));
        let ez = (-2.0 * (x * y - z * w)).atan2(1.0 - 2.0 * (y * y + z * z));
        [ex, ey, ez]
    } else {
        let ex = (2.0 * (y * z + x * w)).atan2(1.0 - 2.0 * (x * x + z * z));
        [ex, ey, 0.0]
    }
}
