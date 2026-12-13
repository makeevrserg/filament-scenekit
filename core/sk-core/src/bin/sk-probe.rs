use serde_json::{Map, Value as Json, json};
use sk_core::lsystem::model::LSystem;
use sk_core::lsystem::util::build_empty_lsystem;
use sk_core::manifest::model::Manifest;
use sk_core::scene::model::Scene;
use sk_core::value::model::Value;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DEFAULT_STEP_DURATION: Duration = Duration::from_nanos(16_666_667);
const BOUNDARY_EPSILON: Duration = Duration::from_micros(10);

struct CliError(String);

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl fmt::Debug for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for CliError {}

struct ScheduledAction {
    at: Duration,
    op: String,
    name: String,
    kind: String,
    value: String,
}

struct ProbeSpec<'a> {
    times: Vec<Duration>,
    dt: Duration,
    with_instances: bool,
    lsys_level: u32,
    actions: Vec<ScheduledAction>,
    kv: HashMap<&'a str, &'a str>,
}

struct Recorder {
    elapsed: Duration,
    tick_index: u64,
    events: Vec<Json>,
    changes: Vec<Json>,
}

impl Recorder {
    fn new() -> Self {
        Self {
            elapsed: Duration::ZERO,
            tick_index: 0,
            events: Vec::new(),
            changes: Vec::new(),
        }
    }

    fn step(&mut self, scene: &mut Scene, step: Duration) {
        let before = scene.collect_layer_states();
        scene.tick(step);
        self.elapsed = self.elapsed.saturating_add(step);
        let seconds = self.elapsed.as_secs_f64();
        for event in scene.take_events() {
            self.events.push(json!({
                "tick": self.tick_index,
                "t": seconds,
                "name": event.name,
                "payload": {},
            }));
        }
        let after = scene.collect_layer_states();
        for (previous, current) in before.into_iter().zip(after) {
            if previous.state != current.state {
                self.changes.push(json!({
                    "tick": self.tick_index,
                    "t": seconds,
                    "layer": previous.layer,
                    "from": previous.state,
                    "to": current.state,
                }));
            }
        }
        self.tick_index += 1;
    }
}

#[expect(
    clippy::print_stdout,
    reason = "probe CLI reports diagnostic and benchmark output to stdout"
)]
fn print_line(message: &str) {
    println!("{message}");
}

fn parse_binding_value(kind: &str, text: &str) -> Value {
    match kind {
        "bool" => Value::Bool(text == "true"),
        "enum" | "string" => Value::Text(text.to_string()),
        _ => Value::Number(text.parse().unwrap_or(0.0)),
    }
}

fn format_value_json(value: &Value) -> Json {
    match value {
        Value::Number(number) => json!(number),
        Value::Bool(flag) => json!(flag),
        Value::Text(text) => json!(text),
        Value::Vector(items) => json!(items),
    }
}

fn parse_seconds(text: &str) -> Result<Duration, CliError> {
    let seconds: f64 = text
        .trim()
        .parse()
        .map_err(|error| CliError(format!("bad time {text}: {error}")))?;
    Duration::try_from_secs_f64(seconds)
        .map_err(|error| CliError(format!("bad time {text}: {error}")))
}

fn parse_actions(spec: Option<&&str>) -> Vec<ScheduledAction> {
    let Some(raw) = spec else {
        return Vec::new();
    };
    let mut actions: Vec<ScheduledAction> = raw
        .split(',')
        .filter(|entry| !entry.is_empty())
        .filter_map(|item| {
            let parts: Vec<&str> = item.split('/').collect();
            let seconds: f64 = parts.first()?.parse().ok()?;
            let at = Duration::try_from_secs_f64(seconds).ok()?;
            Some(ScheduledAction {
                at,
                op: parts.get(1)?.to_string(),
                name: parts.get(2)?.to_string(),
                kind: parts.get(3).unwrap_or(&"").to_string(),
                value: parts.get(4).unwrap_or(&"").to_string(),
            })
        })
        .collect();
    actions.sort_by_key(|action| action.at);
    actions
}

fn parse_probe_spec(spec: &str) -> Result<ProbeSpec<'_>, CliError> {
    let kv: HashMap<&str, &str> = spec
        .split(';')
        .filter_map(|item| item.split_once('='))
        .collect();
    let mut times: Vec<Duration> = kv
        .get("times")
        .unwrap_or(&"0")
        .split(',')
        .map(parse_seconds)
        .collect::<Result<_, _>>()?;
    times.sort();
    let dt = match kv.get("dt") {
        Some(text) => {
            let millis: f64 = text
                .parse()
                .map_err(|error| CliError(format!("bad dt {text}: {error}")))?;
            Duration::try_from_secs_f64(millis / 1000.0)
                .map_err(|error| CliError(format!("bad dt {text}: {error}")))?
        }
        None => DEFAULT_STEP_DURATION,
    };
    let with_instances = kv.get("noinst") != Some(&"1");
    let lsys_level: u32 = kv
        .get("lsys")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let actions = parse_actions(kv.get("act"));
    Ok(ProbeSpec {
        times,
        dt,
        with_instances,
        lsys_level,
        actions,
        kv,
    })
}

fn apply_initial_bindings(scene: &mut Scene, kv: &HashMap<&str, &str>, name: &str) {
    let set_items = kv
        .get("set")
        .map(|raw| raw.split(',').collect::<Vec<_>>())
        .unwrap_or_default();
    for item in set_items.into_iter().filter(|entry| !entry.is_empty()) {
        let parts: Vec<&str> = item.split(':').collect();
        if let [binding, kind, value] = parts.as_slice()
            && let Err(error) = scene.set_binding(binding, parse_binding_value(kind, value))
        {
            print_line(&format!("{name}: set {binding}: {error}"));
        }
    }
    let fire_items = kv
        .get("fire")
        .map(|raw| raw.split(',').collect::<Vec<_>>())
        .unwrap_or_default();
    for trigger in fire_items.into_iter().filter(|entry| !entry.is_empty()) {
        if let Err(error) = scene.fire(trigger) {
            print_line(&format!("{name}: fire {trigger}: {error}"));
        }
    }
}

fn load_deform_base(path: &str) -> Option<Vec<f32>> {
    let text = std::fs::read_to_string(path).ok()?;
    let doc: Json = serde_json::from_str(&text).ok()?;
    let positions = doc
        .get("meshes")?
        .as_object()?
        .values()
        .next()?
        .get("positions")?
        .as_array()?;
    Some(
        positions
            .iter()
            .filter_map(|value| value.as_f64().map(|number| number as f32))
            .collect(),
    )
}

fn build_lsystem_json(system: &LSystem, level: u32) -> Json {
    let frames: Vec<Json> = system
        .frames()
        .iter()
        .map(|frame| {
            json!({
                "s": frame.symbol.to_string(),
                "p": frame.position,
                "h": frame.heading,
                "l": frame.left,
                "u": frame.up,
                "sc": frame.scale[0],
                "s3": frame.scale,
                "b": frame.birth,
            })
        })
        .collect();
    let geometry = if level >= 2 {
        let mesh = system.geometry();
        let groups: Vec<Json> = mesh
            .groups
            .iter()
            .map(|group| {
                json!({
                    "material": group.material,
                    "start": group.start,
                    "count": group.count,
                })
            })
            .collect();
        json!({
            "epoch": system.epoch(),
            "topology": if mesh.lines { "lines" } else { "triangles" },
            "positions": mesh.positions,
            "normals": mesh.normals,
            "uvs": mesh.uvs,
            "flow": mesh.flow,
            "indices": mesh.indices,
            "groups": groups,
        })
    } else {
        Json::Null
    };
    let flow = system.pulses().map_or(Json::Null, |table| {
        json!({
            "rows": table.rows,
            "count": table.count,
            "capacity": table.capacity,
            "length": table.length,
            "tail": table.tail,
            "spread": table.spread,
        })
    });
    json!({
        "epoch": system.epoch(),
        "error": system.find_error(),
        "frames": frames,
        "flow": flow,
        "geometry": geometry,
    })
}

fn collect_sample_instances(scene: &Scene) -> Map<String, Json> {
    let mut instances = Map::new();
    for generator in scene.generators() {
        let mut modules = Map::new();
        for module in &generator.modules {
            let transforms: Vec<f32> = module.transforms.iter().flatten().copied().collect();
            let colors: Vec<f32> = module.select_colors().flatten().collect();
            modules.insert(module.symbol.clone(), json!({"m": transforms, "c": colors}));
        }
        instances.insert(generator.id.clone(), Json::Object(modules));
    }
    instances
}

fn collect_sample_lsystems(scene: &Scene, level: u32) -> Map<String, Json> {
    let mut systems = Map::new();
    for generator in scene
        .manifest()
        .generators
        .iter()
        .filter(|entry| entry.kind == "lsystem")
    {
        if let Some(system) = scene.find_lsystem(&generator.id) {
            systems.insert(generator.id.clone(), build_lsystem_json(system, level));
        }
    }
    systems
}

fn collect_sample(
    scene: &Scene,
    at: Duration,
    tick_index: u64,
    with_instances: bool,
    lsys_level: u32,
    deform_base: Option<&Vec<f32>>,
) -> Json {
    let worlds: Vec<f32> = scene
        .node_worlds()
        .iter()
        .flat_map(|matrix| matrix.0)
        .collect();
    let instances = if with_instances {
        collect_sample_instances(scene)
    } else {
        Map::new()
    };
    let bindings: Map<String, Json> = scene
        .collect_bindings()
        .iter()
        .map(|entry| (entry.id.clone(), format_value_json(&entry.value)))
        .collect();
    let states: Vec<String> = scene
        .collect_layer_states()
        .into_iter()
        .map(|entry| entry.state)
        .collect();
    let props: Map<String, Json> = scene
        .collect_properties()
        .iter()
        .map(|entry| (entry.pointer.clone(), format_value_json(&entry.value)))
        .collect();
    let mut sample = json!({
        "t": at.as_secs_f64(),
        "tick": tick_index.saturating_sub(1),
        "worlds": worlds,
        "instances": instances,
        "bindings": bindings,
        "states": states,
        "props": props,
    });
    if lsys_level > 0 {
        sample["lsystems"] = Json::Object(collect_sample_lsystems(scene, lsys_level));
    }
    if let Some(base) = deform_base {
        let mut deformed = Map::new();
        for uid in scene.collect_deformed_nodes() {
            let mut positions = base.clone();
            scene.deform_mesh(&uid, &mut positions, &mut []);
            deformed.insert(uid, json!(positions));
        }
        sample["deformed"] = Json::Object(deformed);
    }
    sample
}

fn apply_due_actions(
    scene: &mut Scene,
    actions: &[ScheduledAction],
    next_action: &mut usize,
    at: Duration,
    name: &str,
) {
    let cutoff = at.saturating_add(Duration::from_nanos(1));
    while *next_action < actions.len() && actions[*next_action].at <= cutoff {
        let action = &actions[*next_action];
        *next_action += 1;
        let result = match action.op.as_str() {
            "set" => scene
                .set_binding(
                    &action.name,
                    parse_binding_value(&action.kind, &action.value),
                )
                .map_err(|error| error.to_string()),
            "fire" => scene.fire(&action.name).map_err(|error| error.to_string()),
            other => Err(format!("unknown action {other}")),
        };
        if let Err(error) = result {
            print_line(&format!(
                "{name}: action {}/{}/{}: {error}",
                action.at.as_secs_f64(),
                action.op,
                action.name
            ));
        }
    }
}

struct ManifestMetadata {
    nodes: Vec<Json>,
    generators: Vec<Json>,
}

fn build_manifest_metadata(scene: &Scene) -> ManifestMetadata {
    let nodes: Vec<Json> = scene
        .manifest()
        .nodes
        .iter()
        .map(|node| json!({"uid": node.uid, "name": node.name}))
        .collect();
    let generators: Vec<Json> = scene
        .generators()
        .iter()
        .map(|generator| {
            let modules: Vec<Json> = generator
                .modules
                .iter()
                .map(|module| json!({"symbol": module.symbol, "datablock": module.datablock}))
                .collect();
            json!({"id": generator.id, "node": generator.node, "modules": modules})
        })
        .collect();
    ManifestMetadata { nodes, generators }
}

fn collect_probe_samples(
    scene: &mut Scene,
    spec: &ProbeSpec<'_>,
    deform_base: Option<&Vec<f32>>,
    recorder: &mut Recorder,
    name: &str,
) -> Vec<Json> {
    let mut boundaries: Vec<Duration> = spec
        .times
        .iter()
        .copied()
        .chain(spec.actions.iter().map(|action| action.at))
        .collect();
    boundaries.sort();
    boundaries.dedup();
    let mut samples = Vec::with_capacity(spec.times.len());
    let mut next_action = 0;
    for at in boundaries {
        while recorder.elapsed.saturating_add(BOUNDARY_EPSILON) < at {
            let remaining = at.saturating_sub(recorder.elapsed);
            let step = spec.dt.min(remaining);
            recorder.step(scene, step);
        }
        if spec.times.contains(&at) {
            samples.push(collect_sample(
                scene,
                at,
                recorder.tick_index,
                spec.with_instances,
                spec.lsys_level,
                deform_base,
            ));
        }
        apply_due_actions(scene, &spec.actions, &mut next_action, at, name);
    }
    samples
}

fn run_probe(manifest: &Path, spec_text: &str, out: &Path) -> Result<(), CliError> {
    let spec = parse_probe_spec(spec_text)?;
    let json_text = std::fs::read_to_string(manifest)
        .map_err(|error| CliError(format!("{}: {error}", manifest.display())))?;
    let mut scene = Scene::from_json(&json_text)
        .map_err(|error| CliError(format!("{}: {error}", manifest.display())))?;
    let name = manifest.display().to_string();
    apply_initial_bindings(&mut scene, &spec.kv, &name);

    let metadata = build_manifest_metadata(&scene);
    let deform_base = spec
        .kv
        .get("deformbase")
        .and_then(|path| load_deform_base(path));
    let layers: Vec<String> = scene
        .collect_layer_states()
        .into_iter()
        .map(|entry| entry.layer)
        .collect();
    let mut recorder = Recorder::new();
    for event in scene.take_events() {
        recorder
            .events
            .push(json!({"tick": 0, "t": 0.0, "name": event.name, "payload": {}}));
    }
    recorder.step(&mut scene, Duration::ZERO);
    let samples = collect_probe_samples(
        &mut scene,
        &spec,
        deform_base.as_ref(),
        &mut recorder,
        &name,
    );

    let doc = json!({
        "nodes": metadata.nodes,
        "generators": metadata.generators,
        "samples": samples,
        "layers": layers,
        "events": recorder.events,
        "changes": recorder.changes,
    });
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| CliError(format!("{}: {error}", parent.display())))?;
    }
    std::fs::write(out, doc.to_string())
        .map_err(|error| CliError(format!("{}: {error}", out.display())))
}

fn run_batch(batch: &Path, out_dir: &Path) -> Result<(), CliError> {
    let text = std::fs::read_to_string(batch)
        .map_err(|error| CliError(format!("{}: {error}", batch.display())))?;
    let mut failures = Vec::new();
    for line in text.lines().filter(|entry| !entry.trim().is_empty()) {
        let parts: Vec<&str> = line.splitn(3, '|').collect();
        let [manifest, out, spec] = parts.as_slice() else {
            failures.push(format!("skip malformed line: {line}"));
            continue;
        };
        let name = Path::new(out)
            .file_name()
            .ok_or_else(|| CliError(format!("no file name in {out}")))?;
        let target: PathBuf = out_dir.join(name);
        if let Err(error) = run_probe(Path::new(manifest), spec, &target) {
            failures.push(format!("FAIL {}: {error}", target.display()));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        let count = failures.len();
        Err(CliError(format!(
            "{}\n{count} probe(s) failed",
            failures.join("\n")
        )))
    }
}

fn run_lsystem_bench(
    manifest: &Path,
    from_text: &str,
    to_text: &str,
    steps_text: &str,
) -> Result<(), CliError> {
    let text = std::fs::read_to_string(manifest)
        .map_err(|error| CliError(format!("{}: {error}", manifest.display())))?;
    let parsed: Manifest =
        serde_json::from_str(&text).map_err(|error| CliError(error.to_string()))?;
    let from: f64 = from_text
        .parse()
        .map_err(|_| CliError("bad from".to_string()))?;
    let to: f64 = to_text
        .parse()
        .map_err(|_| CliError("bad to".to_string()))?;
    let steps: u32 = steps_text
        .parse()
        .map_err(|_| CliError("bad steps".to_string()))?;
    for def in parsed
        .generators
        .iter()
        .filter(|generator| generator.kind == "lsystem")
    {
        let mut recipe = def.lsystem.clone();
        let mut system = build_empty_lsystem();
        let mut total = Duration::ZERO;
        let mut worst = Duration::ZERO;
        let mut worst_at = 0.0_f64;
        for step in 0..=steps {
            recipe.growth = from + (to - from) * f64::from(step) / f64::from(steps.max(1));
            let start = Instant::now();
            system.update(&recipe);
            let elapsed = start.elapsed();
            total = total.saturating_add(elapsed);
            if elapsed > worst {
                worst = elapsed;
                worst_at = recipe.growth;
            }
        }
        let mesh = system.geometry();
        let mean_ms = total.as_secs_f64() * 1000.0 / f64::from(steps + 1);
        let worst_ms = worst.as_secs_f64() * 1000.0;
        print_line(&format!(
            "{}: mean {mean_ms:.3} ms, worst {worst_ms:.3} ms at growth {worst_at:.3}; last: {} frames, {} vertices, {} indices, error {:?}",
            def.id,
            system.frames().len(),
            mesh.positions.len() / 3,
            mesh.indices.len(),
            system.find_error()
        ));
    }
    Ok(())
}

fn main() -> Result<(), CliError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, batch, out_dir] if flag == "--batch" => {
            run_batch(Path::new(batch), Path::new(out_dir))
        }
        [flag, manifest, from, to, steps] if flag == "--bench" => {
            run_lsystem_bench(Path::new(manifest), from, to, steps)
        }
        [manifest, spec, out] => run_probe(Path::new(manifest), spec, Path::new(out)),
        _ => Err(CliError(
            "usage: sk-probe <manifest.json> <spec> <out.json> | sk-probe --batch <batch.txt> <out_dir>"
                .to_string(),
        )),
    }
}
