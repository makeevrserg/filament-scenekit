use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Map, Value as Json, json};
use sk_core::{Scene, Value};

const DEFAULT_DT_MS: f32 = 1000.0 / 60.0;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [flag, batch, out_dir] if flag == "--batch" => run_batch(Path::new(batch), Path::new(out_dir)),
        [flag, manifest, from, to, steps] if flag == "--bench" => bench(Path::new(manifest), from, to, steps),
        [manifest, spec, out] => probe(Path::new(manifest), spec, Path::new(out)),
        _ => Err("usage: sk-probe <manifest.json> <spec> <out.json> | sk-probe --batch <batch.txt> <out_dir>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run_batch(batch: &Path, out_dir: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(batch).map_err(|e| format!("{}: {e}", batch.display()))?;
    let mut failures = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.splitn(3, '|').collect();
        let [manifest, out, spec] = parts.as_slice() else {
            eprintln!("skip malformed line: {line}");
            failures += 1;
            continue;
        };
        let name = Path::new(out).file_name().ok_or_else(|| format!("no file name in {out}"))?;
        let target: PathBuf = out_dir.join(name);
        if let Err(error) = probe(Path::new(manifest), spec, &target) {
            eprintln!("FAIL {}: {error}", target.display());
            failures += 1;
        }
    }
    if failures == 0 { Ok(()) } else { Err(format!("{failures} probe(s) failed")) }
}

struct Action {
    at: f64,
    op: String,
    name: String,
    kind: String,
    value: String,
}

fn binding_value(kind: &str, value: &str) -> Value {
    match kind {
        "bool" => Value::Bool(value == "true"),
        "enum" | "string" => Value::Text(value.to_string()),
        _ => Value::Number(value.parse().unwrap_or(0.0)),
    }
}

fn value_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Number(n) => json!(n),
        Value::Bool(b) => json!(b),
        Value::Text(t) => json!(t),
        Value::Vector(v) => json!(v),
    }
}

fn probe(manifest: &Path, spec: &str, out: &Path) -> Result<(), String> {
    let kv: HashMap<&str, &str> = spec.split(';').filter_map(|item| item.split_once('=')).collect();
    let mut times: Vec<f64> = kv
        .get("times")
        .unwrap_or(&"0")
        .split(',')
        .map(|t| t.trim().parse::<f64>().map_err(|e| format!("bad time {t}: {e}")))
        .collect::<Result<_, _>>()?;
    times.sort_by(f64::total_cmp);
    let dt_ms = kv.get("dt").map(|d| d.parse::<f32>().map_err(|e| format!("bad dt {d}: {e}"))).transpose()?.unwrap_or(DEFAULT_DT_MS);
    let with_instances = kv.get("noinst") != Some(&"1");
    let lsys_level: u32 = kv.get("lsys").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut actions: Vec<Action> = kv
        .get("act")
        .map(|a| {
            a.split(',')
                .filter(|i| !i.is_empty())
                .filter_map(|item| {
                    let p: Vec<&str> = item.split('/').collect();
                    Some(Action {
                        at: p.first()?.parse().ok()?,
                        op: p.get(1)?.to_string(),
                        name: p.get(2)?.to_string(),
                        kind: p.get(3).unwrap_or(&"").to_string(),
                        value: p.get(4).unwrap_or(&"").to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    actions.sort_by(|a, b| a.at.total_cmp(&b.at));
    let json = std::fs::read_to_string(manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let mut scene = Scene::from_json(&json).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let name = manifest.display().to_string();
    for item in kv.get("set").map(|s| s.split(',').collect::<Vec<_>>()).unwrap_or_default().into_iter().filter(|i| !i.is_empty()) {
        let parts: Vec<&str> = item.split(':').collect();
        if let [binding, kind, value] = parts.as_slice()
            && let Err(e) = scene.set_binding(binding, binding_value(kind, value))
        {
            eprintln!("{name}: set {binding}: {e}");
        }
    }
    for trigger in kv.get("fire").map(|s| s.split(',').collect::<Vec<_>>()).unwrap_or_default().into_iter().filter(|i| !i.is_empty()) {
        if let Err(e) = scene.fire(trigger) {
            eprintln!("{name}: fire {trigger}: {e}");
        }
    }

    let nodes: Vec<Json> = scene.manifest().nodes.iter().map(|n| json!({"uid": n.uid, "name": n.name})).collect();
    let generators: Vec<Json> = scene
        .generators()
        .iter()
        .map(|g| {
            let modules: Vec<Json> = g.modules.iter().map(|m| json!({"symbol": m.symbol, "datablock": m.datablock})).collect();
            json!({"id": g.id, "node": g.node, "modules": modules})
        })
        .collect();

    let deform_base: Option<Vec<f32>> = kv.get("deformbase").and_then(|path| {
        let doc: Json = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
        let positions = doc.get("meshes")?.as_object()?.values().next()?.get("positions")?.as_array()?.clone();
        Some(positions.iter().filter_map(|v| v.as_f64().map(|f| f as f32)).collect())
    });
    let mut samples = Vec::with_capacity(times.len());
    let layers: Vec<String> = scene.layer_states().into_iter().map(|(l, _)| l).collect();
    let mut rec = Recorder::default();
    for event in scene.take_events() {
        rec.events.push(json!({"tick": 0, "t": 0.0, "name": event.name, "payload": {}}));
    }
    rec.step(&mut scene, 0.0);
    let mut boundaries: Vec<f64> = times.iter().copied().chain(actions.iter().map(|a| a.at)).collect();
    boundaries.sort_by(f64::total_cmp);
    boundaries.dedup();
    let mut next_action = 0;
    for at in boundaries {
        while rec.elapsed_ms < at * 1000.0 - 0.01 {
            let step = (dt_ms as f64).min(at * 1000.0 - rec.elapsed_ms) as f32;
            rec.step(&mut scene, step);
        }
        if times.iter().any(|t| (t - at).abs() < 1e-12) {
            let worlds: Vec<f32> = scene.node_worlds().iter().flat_map(|m| m.0).collect();
            let mut instances = Map::new();
            if with_instances {
                for g in scene.generators() {
                    let mut modules = Map::new();
                    for m in &g.modules {
                        let transforms: Vec<f32> = m.transforms.iter().flatten().copied().collect();
                        let colors: Vec<f32> = m.select_colors().flatten().collect();
                        modules.insert(m.symbol.clone(), json!({"m": transforms, "c": colors}));
                    }
                    instances.insert(g.id.clone(), Json::Object(modules));
                }
            }
            let bindings: Map<String, Json> = scene.bindings().iter().map(|(k, v)| (k.clone(), value_json(v))).collect();
            let states: Vec<String> = scene.layer_states().into_iter().map(|(_, s)| s).collect();
            let props: Map<String, Json> = scene.properties().iter().map(|entry| (entry.pointer.clone(), value_json(&entry.value))).collect();
            let mut sample = json!({"t": at, "tick": rec.tick_index - 1, "worlds": worlds, "instances": instances, "bindings": bindings,
                "states": states, "props": props});
            if lsys_level > 0 {
                let mut systems = Map::new();
                for g in scene.manifest().generators.iter().filter(|g| g.kind == "lsystem") {
                    if let Some(system) = scene.lsystem(&g.id) {
                        systems.insert(g.id.clone(), lsystem_json(system, lsys_level));
                    }
                }
                sample["lsystems"] = Json::Object(systems);
            }
            if let Some(base) = &deform_base {
                let mut deformed = Map::new();
                for uid in scene.deformed_nodes() {
                    let mut positions = base.clone();
                    scene.deform_mesh(&uid, &mut positions, &mut []);
                    deformed.insert(uid, json!(positions));
                }
                sample["deformed"] = Json::Object(deformed);
            }
            samples.push(sample);
        }
        while next_action < actions.len() && actions[next_action].at <= at + 1e-9 {
            let a = &actions[next_action];
            next_action += 1;
            let result = match a.op.as_str() {
                "set" => scene.set_binding(&a.name, binding_value(&a.kind, &a.value)),
                "fire" => scene.fire(&a.name),
                other => Err(format!("unknown action {other}")),
            };
            if let Err(e) = result {
                eprintln!("{name}: action {}/{}/{}: {e}", a.at, a.op, a.name);
            }
        }
    }
    let doc = json!({"nodes": nodes, "generators": generators, "samples": samples, "layers": layers, "events": rec.events, "changes": rec.changes});
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(out, doc.to_string()).map_err(|e| format!("{}: {e}", out.display()))
}

#[derive(Default)]
struct Recorder {
    elapsed_ms: f64,
    tick_index: u64,
    events: Vec<Json>,
    changes: Vec<Json>,
}

impl Recorder {
    fn step(&mut self, scene: &mut Scene, step_ms: f32) {
        let before = scene.layer_states();
        scene.tick_ms(step_ms);
        self.elapsed_ms += step_ms as f64;
        let t = self.elapsed_ms / 1000.0;
        for event in scene.take_events() {
            self.events.push(json!({"tick": self.tick_index, "t": t, "name": event.name, "payload": {}}));
        }
        for ((layer, from), (_, to)) in before.into_iter().zip(scene.layer_states()) {
            if from != to {
                self.changes.push(json!({"tick": self.tick_index, "t": t, "layer": layer, "from": from, "to": to}));
            }
        }
        self.tick_index += 1;
    }
}

fn lsystem_json(system: &sk_core::lsystem::LSystem, level: u32) -> Json {
    let frames: Vec<Json> = system
        .frames()
        .iter()
        .map(|f| json!({"s": f.symbol.to_string(), "p": f.position, "h": f.heading, "l": f.left, "u": f.up, "sc": f.scale[0], "s3": f.scale, "b": f.birth}))
        .collect();
    let geometry = if level >= 2 {
        let g = system.geometry();
        let groups: Vec<Json> = g.groups.iter().map(|gr| json!({"material": gr.material, "start": gr.start, "count": gr.count})).collect();
        json!({"epoch": system.epoch(), "topology": if g.lines { "lines" } else { "triangles" }, "positions": g.positions, "normals": g.normals,
            "uvs": g.uvs, "flow": g.flow, "indices": g.indices, "groups": groups})
    } else {
        Json::Null
    };
    let flow = system.pulses().map_or(Json::Null, |t| {
        json!({"rows": t.rows, "count": t.count, "capacity": t.capacity, "length": t.length, "tail": t.tail, "spread": t.spread})
    });
    json!({"epoch": system.epoch(), "error": system.error(), "frames": frames, "flow": flow, "geometry": geometry})
}

fn bench(manifest: &Path, from: &str, to: &str, steps: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let parsed: sk_core::manifest::Manifest = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let from: f64 = from.parse().map_err(|_| "bad from")?;
    let to: f64 = to.parse().map_err(|_| "bad to")?;
    let steps: u32 = steps.parse().map_err(|_| "bad steps")?;
    for def in parsed.generators.iter().filter(|g| g.kind == "lsystem") {
        let mut recipe = def.lsystem.clone();
        let mut system = sk_core::lsystem::LSystem::default();
        let (mut total, mut worst, mut worst_at) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..=steps {
            recipe.growth = from + (to - from) * f64::from(i) / f64::from(steps.max(1));
            let start = std::time::Instant::now();
            system.update(&recipe);
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            total += ms;
            if ms > worst {
                worst = ms;
                worst_at = recipe.growth;
            }
        }
        let g = system.geometry();
        println!(
            "{}: mean {:.3} ms, worst {:.3} ms at growth {:.3}; last: {} frames, {} vertices, {} indices, error {:?}",
            def.id,
            total / f64::from(steps + 1),
            worst,
            worst_at,
            system.frames().len(),
            g.positions.len() / 3,
            g.indices.len(),
            system.error()
        );
    }
    Ok(())
}
