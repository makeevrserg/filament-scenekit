use crate::expr::util::eval_expr;
use crate::graph::model::{ChannelWrite, Graph, GraphInputs, NodeState};
use crate::value::model::Value;
use crate::value::util::find_value_from_json;
use serde_json::Value as Json;
use std::collections::HashMap;
use std::ops::{Div as _, Mul as _};

fn is_usable_value(value: &Value) -> bool {
    match value {
        Value::Number(number) => number.is_finite(),
        Value::Vector(items) => items.iter().all(|item| item.is_finite()),
        _ => true,
    }
}

fn read_text(graph: &Graph, node_index: usize, name: &str, default: &str) -> String {
    graph.nodes[node_index]
        .consts
        .get(name)
        .and_then(Json::as_str)
        .unwrap_or(default)
        .to_string()
}

fn eval_node(graph: &mut Graph, node_index: usize, port: &str, io: &mut GraphInputs) -> Value {
    if graph.nodes[node_index].kind == "property" {
        let Some(&channel) = graph.nodes[node_index].channels.get(port) else {
            return Value::Number(0.0);
        };
        return io.values[channel]
            .clone()
            .or_else(|| io.base[channel].clone())
            .unwrap_or(Value::Number(0.0));
    }
    if let Some(cached) = &graph.memo[node_index] {
        return cached.clone();
    }
    if graph.visiting[node_index] {
        return Value::Number(0.0);
    }
    graph.visiting[node_index] = true;
    let value = compute_node(graph, node_index, io);
    graph.visiting[node_index] = false;
    graph.memo[node_index] = Some(value.clone());
    value
}

fn read_input(
    graph: &mut Graph,
    node_index: usize,
    name: &str,
    default: Value,
    io: &mut GraphInputs,
) -> Value {
    if let Some(target) = graph.nodes[node_index].links.get(name).cloned() {
        return eval_node(graph, target.node, &target.port, io);
    }
    graph.nodes[node_index]
        .consts
        .get(name)
        .and_then(find_value_from_json)
        .unwrap_or(default)
}

fn read_number(
    graph: &mut Graph,
    node_index: usize,
    name: &str,
    default: f64,
    io: &mut GraphInputs,
) -> f64 {
    read_input(graph, node_index, name, Value::Number(default), io).to_number()
}

fn eval_formula(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let links = graph.nodes[node_index].links.clone();
    let mut vars = HashMap::new();
    for (name, target) in links {
        vars.insert(name, eval_node(graph, target.node, &target.port, io));
    }
    let Some(expr) = &graph.nodes[node_index].expr else {
        return Value::Number(0.0);
    };
    let Ok(value) = eval_expr(expr, &|name| vars.get(name).cloned()) else {
        return Value::Number(f64::NAN);
    };
    if graph.nodes[node_index].bool_output {
        Value::Bool(value.is_truthy())
    } else {
        Value::Number(value.to_number())
    }
}

fn eval_range(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let value = read_number(graph, node_index, "value", 0.0, io);
    let in_min = read_number(graph, node_index, "inMin", 0.0, io);
    let in_max = read_number(graph, node_index, "inMax", 1.0, io);
    let out_min = read_number(graph, node_index, "outMin", 0.0, io);
    let out_max = read_number(graph, node_index, "outMax", 1.0, io);
    let clamp = read_input(graph, node_index, "clamp", Value::Bool(true), io).is_truthy();
    let span = in_max - in_min;
    let raw = if span == 0.0 {
        0.0
    } else {
        (value - in_min) / span
    };
    let ratio = if clamp { raw.clamp(0.0, 1.0) } else { raw };
    Value::Number(out_min + ratio * (out_max - out_min))
}

fn eval_math(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let left = read_number(graph, node_index, "a", 0.0, io);
    let right = read_number(graph, node_index, "b", 0.0, io);
    let result = match read_text(graph, node_index, "op", "add").as_str() {
        "sub" => left - right,
        "mul" => left * right,
        "div" => left / right,
        "min" => left.min(right),
        "max" => left.max(right),
        "abs" => left.abs(),
        "pow" => left.powf(right),
        _ => left + right,
    };
    Value::Number(result)
}

fn eval_compare(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let left = read_number(graph, node_index, "a", 0.0, io);
    let right = read_number(graph, node_index, "b", 0.0, io);
    let result = match read_text(graph, node_index, "op", "eq").as_str() {
        "lt" => left < right,
        "gt" => left > right,
        "le" | "lte" => left <= right,
        "ge" | "gte" => left >= right,
        "ne" => left != right,
        _ => left == right,
    };
    Value::Bool(result)
}

fn eval_counter(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let count = read_input(graph, node_index, "count", Value::Bool(false), io).is_truthy();
    let reset = read_input(graph, node_index, "reset", Value::Bool(false), io).is_truthy();
    let current = match graph.state[node_index] {
        NodeState::Count(number) => number,
        _ => 0.0,
    };
    let next = if reset {
        0.0
    } else if count {
        current + 1.0
    } else {
        current
    };
    graph.state[node_index] = NodeState::Count(next);
    Value::Number(next)
}

fn eval_toggle(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let flip = read_input(graph, node_index, "value", Value::Bool(false), io).is_truthy();
    let current = match graph.state[node_index] {
        NodeState::Toggle(flag) => flag,
        _ => read_input(graph, node_index, "initial", Value::Bool(false), io).is_truthy(),
    };
    let next = if flip { !current } else { current };
    graph.state[node_index] = NodeState::Toggle(next);
    Value::Bool(next)
}

fn step_smooth_tween(
    current: NodeState,
    target: f64,
    dt_ms: f64,
    duration: f64,
    mode: &str,
    steps: f64,
) -> NodeState {
    let NodeState::Smooth { x, v, from, to, t } = current else {
        return NodeState::Smooth {
            x: target,
            v: 0.0,
            from: target,
            to: target,
            t: 0.0,
        };
    };
    let (next_from, next_to, base_t) = if target != to {
        (x, target, 0.0)
    } else {
        (from, to, t)
    };
    let next_t = base_t + dt_ms;
    let duration_ms = duration * 1000.0;
    let linear_progress = if duration > 0.0 {
        next_t.div(duration_ms).min(1.0)
    } else {
        1.0
    };
    let progress = if mode == "stepped" && steps > 0.0 {
        let scaled = linear_progress * steps + 1e-9;
        scaled.floor() / steps
    } else {
        linear_progress
    };
    let next_x = next_from + (next_to - next_from) * progress;
    NodeState::Smooth {
        x: next_x,
        v,
        from: next_from,
        to: next_to,
        t: next_t,
    }
}

fn eval_smooth(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let target = read_number(graph, node_index, "value", 0.0, io);
    let mode = read_text(graph, node_index, "mode", "tween");
    let duration = graph.nodes[node_index]
        .consts
        .get("duration")
        .and_then(Json::as_f64)
        .unwrap_or(0.3);
    let stiffness = read_number(graph, node_index, "stiffness", 100.0, io);
    let damping = read_number(graph, node_index, "damping", 10.0, io);
    let mass = read_number(graph, node_index, "mass", 1.0, io).max(1e-6);
    let steps = read_number(graph, node_index, "steps", 0.0, io);
    let dt_ms = io.dt_ms;
    let dt = dt_ms / 1000.0;
    let next_state = match graph.state[node_index].clone() {
        NodeState::Smooth { x, v, from, to, t } if mode == "spring" => {
            let next_v = v + (stiffness * (target - x) - damping * v) / mass * dt;
            let next_x = x + next_v * dt;
            NodeState::Smooth {
                x: next_x,
                v: next_v,
                from,
                to,
                t,
            }
        }
        other => step_smooth_tween(other, target, dt_ms, duration, &mode, steps),
    };
    let output_x = match next_state {
        NodeState::Smooth { x, .. } => x,
        _ => target,
    };
    graph.state[node_index] = next_state;
    Value::Number(output_x)
}

fn compute_node(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) -> Value {
    let kind = graph.nodes[node_index].kind.clone();
    match kind.as_str() {
        "input" => {
            if graph.nodes[node_index].links.contains_key("value") {
                return read_input(graph, node_index, "value", Value::Number(0.0), io);
            }
            let binding = graph.nodes[node_index].binding.clone().unwrap_or_default();
            io.bindings
                .find_value(&binding)
                .unwrap_or(Value::Number(0.0))
        }
        "value" | "result" => read_input(graph, node_index, "value", Value::Number(0.0), io),
        "formula" => eval_formula(graph, node_index, io),
        "range" => eval_range(graph, node_index, io),
        "math" => eval_math(graph, node_index, io),
        "mix" => {
            let start = read_number(graph, node_index, "a", 0.0, io);
            let end = read_number(graph, node_index, "b", 1.0, io);
            let weight = read_number(graph, node_index, "t", 0.5, io).clamp(0.0, 1.0);
            Value::Number(start + (end - start) * weight)
        }
        "steps" => {
            let value = read_number(graph, node_index, "value", 0.0, io);
            let steps = read_number(graph, node_index, "steps", 1.0, io);
            Value::Number(if steps > 0.0 {
                value.mul(steps).floor() / steps
            } else {
                value
            })
        }
        "compare" => eval_compare(graph, node_index, io),
        "threshold" => {
            let value = read_number(graph, node_index, "value", 0.0, io);
            let threshold = read_number(graph, node_index, "threshold", 0.5, io);
            Value::Bool(value >= threshold)
        }
        "switch" => {
            let cond = read_input(graph, node_index, "condition", Value::Bool(false), io);
            let port = if cond.is_truthy() { "on" } else { "off" };
            read_input(graph, node_index, port, Value::Number(0.0), io)
        }
        "counter" => eval_counter(graph, node_index, io),
        "toggle" => eval_toggle(graph, node_index, io),
        "smooth" => eval_smooth(graph, node_index, io),
        _ => Value::Number(0.0),
    }
}

fn apply_input_node(graph: &mut Graph, node_index: usize, io: &mut GraphInputs) {
    let value = eval_node(graph, node_index, "value", io);
    let Some(binding) = graph.nodes[node_index].binding.clone() else {
        return;
    };
    if is_usable_value(&value) {
        io.bindings.write(&binding, value);
    } else {
        io.bindings.reset(&binding);
    }
}

pub(crate) fn is_graph_empty(graph: &Graph) -> bool {
    graph.nodes.is_empty()
}

pub(crate) fn run_graph_pre(graph: &mut Graph, io: &mut GraphInputs) {
    graph.memo.iter_mut().for_each(|slot| *slot = None);
    for node_index in 0..graph.nodes.len() {
        let is_linked_input = graph.nodes[node_index].kind == "input"
            && graph.nodes[node_index].links.contains_key("value");
        if is_linked_input {
            apply_input_node(graph, node_index, io);
        } else if matches!(
            graph.nodes[node_index].kind.as_str(),
            "smooth" | "counter" | "toggle"
        ) {
            eval_node(graph, node_index, "out", io);
        }
    }
}

pub(crate) fn run_graph_post(graph: &mut Graph, io: &mut GraphInputs) -> Vec<ChannelWrite> {
    let mut writes = Vec::new();
    for node_index in 0..graph.nodes.len() {
        if graph.nodes[node_index].kind != "property" {
            continue;
        }
        let links = graph.nodes[node_index].links.clone();
        for (port, target) in links {
            let Some(&channel) = graph.nodes[node_index].channels.get(&port) else {
                continue;
            };
            let value = eval_node(graph, target.node, &target.port, io);
            if is_usable_value(&value) {
                writes.push(ChannelWrite { channel, value });
            }
        }
    }
    writes
}
