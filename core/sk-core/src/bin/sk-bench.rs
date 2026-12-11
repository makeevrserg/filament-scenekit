use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

use serde_json::{Map, Value as Json, json};
use sk_core::{Scene, Value};

const DT_MS: f32 = 1000.0 / 60.0;
const TICKS_PER_SECOND: usize = 60;
const DEFAULT_WARMUP_SECONDS: f64 = 3.0;
const MATRIX_BYTES: usize = 64;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [manifest, out, seconds, rest @ ..] => run(Path::new(manifest), Path::new(out), seconds, rest.first().map_or("", String::as_str)),
        _ => Err("usage: sk-bench <manifest.json> <out.json> <seconds> [scenario=idle|start;warmup=<s>]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Default)]
struct Series(Vec<f64>);

impl Series {
    fn json(&self) -> Json {
        if self.0.is_empty() {
            return json!({"n": 0});
        }
        let mut sorted = self.0.clone();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len();
        let percentile = |p: f64| sorted[(((p * n as f64).ceil() as usize).max(1) - 1).min(n - 1)];
        json!({
            "n": n,
            "mean": sorted.iter().sum::<f64>() / n as f64,
            "p50": percentile(0.5),
            "p95": percentile(0.95),
            "p99": percentile(0.99),
            "max": sorted[n - 1],
            "min": sorted[0],
        })
    }
}

fn resident_megabytes() -> f64 {
    Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|t| t.trim().parse::<f64>().ok())
        .map_or(-1.0, |kb| kb / 1024.0)
}

fn floats_to_bytes(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

#[derive(Default)]
struct Pass {
    series: Vec<(&'static str, Series)>,
}

impl Pass {
    fn add(&mut self, name: &'static str, value: f64) {
        if let Some((_, s)) = self.series.iter_mut().find(|(n, _)| *n == name) {
            s.0.push(value);
        } else {
            self.series.push((name, Series(vec![value])));
        }
    }
}

fn run_pass(scene: &mut Scene, ticks: usize, scenario: &str, seconds: f64, record: bool) -> Pass {
    let mut pass = Pass::default();
    let has = |scene: &Scene, name: &str| scene.bindings().iter().any(|(id, _)| id == name);
    let has_start = has(scene, "start");
    let has_elapsed = has(scene, "work_elapsed");
    for tick in 0..ticks {
        let time = tick as f64 / TICKS_PER_SECOND as f64;
        if scenario == "start" {
            if tick == 0 && has_start {
                let _ = scene.fire("start");
            }
            if has_elapsed {
                let _ = scene.set_binding("work_elapsed", Value::Number((time / seconds).clamp(0.0, 1.0)));
            }
        }
        let start = Instant::now();
        scene.tick_ms(DT_MS);
        let tick_ms = ms(start);

        let start = Instant::now();
        let properties = scene.properties();
        let mut property_bytes = 0usize;
        let mut sink = 0usize;
        for entry in &properties {
            let components = entry.value.components();
            property_bytes += entry.pointer.len() + 8 * components.len();
            sink += components.len();
        }
        let properties_ms = ms(start);

        let start = Instant::now();
        let worlds = floats_to_bytes(scene.node_worlds().iter().flat_map(|m| m.0));
        let worlds_ms = ms(start);

        let start = Instant::now();
        let mut modules = 0usize;
        let mut transform_bytes = 0usize;
        let mut color_bytes = 0usize;
        for generator in scene.generators() {
            let _info = (generator.id.clone(), generator.node.clone());
            for module in &generator.modules {
                let packed = floats_to_bytes(module.transforms.iter().flatten().copied());
                transform_bytes += packed.len();
                color_bytes += module.select_colors().len() * 16;
                sink += packed.len() & 1;
                modules += 1;
            }
        }
        let modules_ms = ms(start);
        std::hint::black_box(sink);
        if !record {
            continue;
        }
        pass.add("tick_ms", tick_ms);
        pass.add("pull_properties_ms", properties_ms);
        pass.add("pull_worlds_ms", worlds_ms);
        pass.add("pull_module_transforms_ms", modules_ms);
        pass.add("tick_plus_pull_ms", tick_ms + properties_ms + worlds_ms + modules_ms);
        pass.add("property_count", properties.len() as f64);
        pass.add("property_bytes", property_bytes as f64);
        pass.add("world_bytes", worlds.len() as f64);
        pass.add("module_count", modules as f64);
        pass.add("module_transform_bytes", transform_bytes as f64);
        pass.add("module_color_bytes_computed_not_fetched", color_bytes as f64);
        pass.add("instances", (transform_bytes / MATRIX_BYTES) as f64);
    }
    pass
}

fn run(manifest: &Path, out: &Path, seconds: &str, spec: &str) -> Result<(), String> {
    let seconds: f64 = seconds.parse().map_err(|_| "bad seconds")?;
    let options: std::collections::HashMap<&str, &str> = spec.split(';').filter_map(|item| item.split_once('=')).collect();
    let scenario = options.get("scenario").copied().unwrap_or("idle");
    let warmup: f64 = options.get("warmup").map_or(Ok(DEFAULT_WARMUP_SECONDS), |w| w.parse::<f64>().map_err(|_| "bad warmup"))?;
    let text = std::fs::read_to_string(manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let baseline = resident_megabytes();

    let start = Instant::now();
    let mut scene = Scene::from_json(&text).map_err(|e| e.to_string())?;
    let cold_load = ms(start);
    let after_cold = resident_megabytes();
    run_pass(&mut scene, (warmup * TICKS_PER_SECOND as f64) as usize, scenario, seconds, false);
    drop(scene);

    let start = Instant::now();
    let mut scene = Scene::from_json(&text).map_err(|e| e.to_string())?;
    let warm_load = ms(start);
    let after_warm = resident_megabytes();
    let ticks = (seconds * TICKS_PER_SECOND as f64) as usize;
    let pass = run_pass(&mut scene, ticks, scenario, seconds, true);
    let end = resident_megabytes();
    let layers: Vec<String> = scene.layer_states().into_iter().map(|(layer, state)| format!("{layer}={state}")).collect();

    let mut metrics = Map::new();
    for (name, series) in &pass.series {
        metrics.insert((*name).to_string(), series.json());
        println!("  {name:<40} {}", series.json());
    }
    let doc = json!({
        "scene": manifest.display().to_string(),
        "scenario": scenario,
        "seconds": seconds,
        "ticks": ticks,
        "layerStates": layers.join(" "),
        "coldLoadMs": cold_load,
        "warmLoadMs": warm_load,
        "manifestBytes": text.len(),
        "rssMb": {"processStart": baseline, "afterColdLoad": after_cold, "afterWarmLoad": after_warm, "end": end},
        "metrics": metrics,
    });
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(out, doc.to_string()).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("sk-bench {} {scenario}: load cold {cold_load:.1} ms warm {warm_load:.1} ms", manifest.display());
    Ok(())
}
