use std::collections::HashMap;

use serde_json::{Map, Value as Json};

use crate::bindings::Bindings;
use crate::expr::{self, Expr};
use crate::timeline::Channels;
use crate::value::Value;

#[derive(Clone)]
pub(crate) struct Graph {
    nodes: Vec<GNode>,
    state: Vec<NodeState>,
    memo: Vec<Option<Value>>,
    visiting: Vec<bool>,
}

#[derive(Clone)]
struct GNode {
    kind: String,
    consts: Map<String, Json>,
    links: HashMap<String, (usize, String)>,
    binding: Option<String>,
    expr: Option<Expr>,
    bool_output: bool,
    channels: HashMap<String, usize>,
}

#[derive(Clone)]
enum NodeState {
    Empty,
    Smooth { x: f64, v: f64, from: f64, to: f64, t: f64 },
    Count(f64),
    Toggle(bool),
}

pub(crate) struct Inputs<'a> {
    pub bindings: &'a mut Bindings,
    pub dt_ms: f64,
    pub values: &'a [Option<Value>],
    pub base: &'a [Option<Value>],
}

impl Graph {
    pub(crate) fn new(json: Option<&Json>, channels: &mut Channels) -> Self {
        let entries: Vec<(&String, &Json)> = json.and_then(|g| g.get("nodes")).and_then(Json::as_object).map(|m| m.iter().collect()).unwrap_or_default();
        let index: HashMap<&str, usize> = entries.iter().enumerate().map(|(i, (id, _))| (id.as_str(), i)).collect();
        let nodes = entries
            .iter()
            .map(|(_, node)| {
                let kind = node.get("type").and_then(Json::as_str).unwrap_or_default().to_string();
                let consts = node.get("inputs").and_then(Json::as_object).cloned().unwrap_or_default();
                let links: HashMap<String, (usize, String)> = node
                    .get("links")
                    .and_then(Json::as_object)
                    .map(|links| {
                        links
                            .iter()
                            .filter_map(|(port, link)| {
                                let source = *index.get(link.get("node")?.as_str()?)?;
                                let out = link.get("port").and_then(Json::as_str).unwrap_or("out").to_string();
                                Some((port.clone(), (source, out)))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let target = node.get("target").and_then(Json::as_str);
                let mut ports: Vec<String> = node
                    .get("ports")
                    .and_then(Json::as_array)
                    .map(|p| p.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
                    .unwrap_or_default();
                if kind == "property" {
                    for port in node.get("links").and_then(Json::as_object).into_iter().flat_map(|l| l.keys()) {
                        if !ports.contains(port) {
                            ports.push(port.clone());
                        }
                    }
                }
                let wired: HashMap<String, usize> = match (kind.as_str(), target) {
                    ("property", Some(target)) => ports.iter().map(|p| (p.clone(), channels.register(target, p))).collect(),
                    _ => HashMap::new(),
                };
                GNode {
                    expr: consts.get("expression").and_then(Json::as_str).and_then(|e| expr::parse(e).ok()),
                    bool_output: consts.get("output").and_then(Json::as_str) == Some("bool"),
                    binding: node.get("input").and_then(Json::as_str).map(str::to_string),
                    kind,
                    consts,
                    links,
                    channels: wired,
                }
            })
            .collect::<Vec<_>>();
        let n = nodes.len();
        Self { nodes, state: vec![NodeState::Empty; n], memo: vec![None; n], visiting: vec![false; n] }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub(crate) fn pre(&mut self, io: &mut Inputs) {
        self.memo.iter_mut().for_each(|m| *m = None);
        for i in 0..self.nodes.len() {
            let node = &self.nodes[i];
            if node.kind == "input" && node.links.contains_key("value") {
                let v = self.eval(i, "value", io);
                if let Some(binding) = self.nodes[i].binding.clone() {
                    if usable(&v) {
                        io.bindings.write(&binding, v);
                    } else {
                        io.bindings.reset(&binding);
                    }
                }
            } else if matches!(node.kind.as_str(), "smooth" | "counter" | "toggle") {
                self.eval(i, "out", io);
            }
        }
    }

    pub(crate) fn post(&mut self, io: &mut Inputs) -> Vec<(usize, Value)> {
        let mut writes = Vec::new();
        for i in 0..self.nodes.len() {
            if self.nodes[i].kind != "property" {
                continue;
            }
            let links: Vec<(String, (usize, String))> = self.nodes[i].links.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            for (port, (source, out)) in links {
                let Some(&ch) = self.nodes[i].channels.get(&port) else { continue };
                let v = self.eval(source, &out, io);
                if usable(&v) {
                    writes.push((ch, v));
                }
            }
        }
        writes
    }

    fn eval(&mut self, i: usize, port: &str, io: &mut Inputs) -> Value {
        if self.nodes[i].kind == "property" {
            let Some(&ch) = self.nodes[i].channels.get(port) else { return Value::Number(0.0) };
            return io.values[ch].clone().or_else(|| io.base[ch].clone()).unwrap_or(Value::Number(0.0));
        }
        if let Some(v) = &self.memo[i] {
            return v.clone();
        }
        if self.visiting[i] {
            return Value::Number(0.0);
        }
        self.visiting[i] = true;
        let v = self.compute(i, io);
        self.visiting[i] = false;
        self.memo[i] = Some(v.clone());
        v
    }

    fn input(&mut self, i: usize, name: &str, default: Value, io: &mut Inputs) -> Value {
        if let Some((source, port)) = self.nodes[i].links.get(name).cloned() {
            return self.eval(source, &port, io);
        }
        self.nodes[i].consts.get(name).and_then(Value::from_json).unwrap_or(default)
    }

    fn num(&mut self, i: usize, name: &str, default: f64, io: &mut Inputs) -> f64 {
        self.input(i, name, Value::Number(default), io).number()
    }

    fn text(&self, i: usize, name: &str, default: &str) -> String {
        self.nodes[i].consts.get(name).and_then(Json::as_str).unwrap_or(default).to_string()
    }

    fn compute(&mut self, i: usize, io: &mut Inputs) -> Value {
        let kind = self.nodes[i].kind.clone();
        match kind.as_str() {
            "input" => {
                if self.nodes[i].links.contains_key("value") {
                    return self.input(i, "value", Value::Number(0.0), io);
                }
                let binding = self.nodes[i].binding.clone().unwrap_or_default();
                io.bindings.get(&binding).unwrap_or(Value::Number(0.0))
            }
            "value" => self.input(i, "value", Value::Number(0.0), io),
            "result" => self.input(i, "value", Value::Number(0.0), io),
            "formula" => {
                let links: Vec<(String, (usize, String))> = self.nodes[i].links.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                let mut vars = HashMap::new();
                for (name, (source, port)) in links {
                    vars.insert(name, self.eval(source, &port, io));
                }
                let Some(e) = &self.nodes[i].expr else { return Value::Number(0.0) };
                let Ok(v) = expr::eval(e, &|name| vars.get(name).cloned()) else { return Value::Number(f64::NAN) };
                if self.nodes[i].bool_output { Value::Bool(v.truthy()) } else { Value::Number(v.number()) }
            }
            "range" => {
                let v = self.num(i, "value", 0.0, io);
                let (in_min, in_max) = (self.num(i, "inMin", 0.0, io), self.num(i, "inMax", 1.0, io));
                let (out_min, out_max) = (self.num(i, "outMin", 0.0, io), self.num(i, "outMax", 1.0, io));
                let clamp = self.input(i, "clamp", Value::Bool(true), io).truthy();
                let span = in_max - in_min;
                let u = if span == 0.0 { 0.0 } else { (v - in_min) / span };
                let u = if clamp { u.clamp(0.0, 1.0) } else { u };
                Value::Number(out_min + u * (out_max - out_min))
            }
            "math" => {
                let (a, b) = (self.num(i, "a", 0.0, io), self.num(i, "b", 0.0, io));
                Value::Number(match self.text(i, "op", "add").as_str() {
                    "sub" => a - b,
                    "mul" => a * b,
                    "div" => a / b,
                    "min" => a.min(b),
                    "max" => a.max(b),
                    "abs" => a.abs(),
                    "pow" => a.powf(b),
                    _ => a + b,
                })
            }
            "mix" => {
                let (a, b, t) = (self.num(i, "a", 0.0, io), self.num(i, "b", 1.0, io), self.num(i, "t", 0.5, io).clamp(0.0, 1.0));
                Value::Number(a + (b - a) * t)
            }
            "steps" => {
                let (v, steps) = (self.num(i, "value", 0.0, io), self.num(i, "steps", 1.0, io));
                Value::Number(if steps > 0.0 { (v * steps).floor() / steps } else { v })
            }
            "compare" => {
                let (a, b) = (self.num(i, "a", 0.0, io), self.num(i, "b", 0.0, io));
                Value::Bool(match self.text(i, "op", "eq").as_str() {
                    "lt" => a < b,
                    "gt" => a > b,
                    "le" | "lte" => a <= b,
                    "ge" | "gte" => a >= b,
                    "ne" => a != b,
                    _ => a == b,
                })
            }
            "threshold" => {
                let (v, threshold) = (self.num(i, "value", 0.0, io), self.num(i, "threshold", 0.5, io));
                Value::Bool(v >= threshold)
            }
            "switch" => {
                let on = self.input(i, "condition", Value::Bool(false), io).truthy();
                self.input(i, if on { "on" } else { "off" }, Value::Number(0.0), io)
            }
            "counter" => {
                let count = self.input(i, "count", Value::Bool(false), io).truthy();
                let reset = self.input(i, "reset", Value::Bool(false), io).truthy();
                let mut n = match self.state[i] {
                    NodeState::Count(n) => n,
                    _ => 0.0,
                };
                if count {
                    n += 1.0;
                }
                if reset {
                    n = 0.0;
                }
                self.state[i] = NodeState::Count(n);
                Value::Number(n)
            }
            "toggle" => {
                let flip = self.input(i, "value", Value::Bool(false), io).truthy();
                let previous = if let NodeState::Toggle(b) = self.state[i] { Some(b) } else { None };
                let mut on = match previous {
                    Some(b) => b,
                    None => self.input(i, "initial", Value::Bool(false), io).truthy(),
                };
                if flip {
                    on = !on;
                }
                self.state[i] = NodeState::Toggle(on);
                Value::Bool(on)
            }
            "smooth" => {
                let target = self.num(i, "value", 0.0, io);
                let mode = self.text(i, "mode", "tween");
                let duration = self.nodes[i].consts.get("duration").and_then(Json::as_f64).unwrap_or(0.3);
                let stiffness = self.num(i, "stiffness", 100.0, io);
                let damping = self.num(i, "damping", 10.0, io);
                let mass = self.num(i, "mass", 1.0, io).max(1e-6);
                let steps = self.num(i, "steps", 0.0, io);
                let dt_ms = io.dt_ms;
                let dt = dt_ms / 1000.0;
                let (next, x) = match self.state[i].clone() {
                    NodeState::Smooth { mut x, mut v, mut from, mut to, mut t } => {
                        if mode == "spring" {
                            v += (stiffness * (target - x) - damping * v) / mass * dt;
                            x += v * dt;
                        } else {
                            if target != to {
                                from = x;
                                to = target;
                                t = 0.0;
                            }
                            t += dt_ms;
                            let mut p = if duration > 0.0 { (t / (duration * 1000.0)).min(1.0) } else { 1.0 };
                            if mode == "stepped" && steps > 0.0 {
                                p = (p * steps + 1e-9).floor() / steps;
                            }
                            x = from + (to - from) * p;
                        }
                        (NodeState::Smooth { x, v, from, to, t }, x)
                    }
                    _ => (NodeState::Smooth { x: target, v: 0.0, from: target, to: target, t: 0.0 }, target),
                };
                self.state[i] = next;
                Value::Number(x)
            }
            _ => Value::Number(0.0),
        }
    }
}

fn usable(value: &Value) -> bool {
    match value {
        Value::Number(n) => n.is_finite(),
        Value::Vector(v) => v.iter().all(|c| c.is_finite()),
        _ => true,
    }
}
