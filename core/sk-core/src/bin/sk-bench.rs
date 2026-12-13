use serde_json::{Map, Value as Json, json};
use sk_core::scene::model::Scene;
use sk_core::value::model::Value;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::ops::Mul as _;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const STEP_DURATION: Duration = Duration::from_nanos(16_666_667);
const TICKS_PER_SECOND: usize = 60;
const DEFAULT_WARMUP: Duration = Duration::from_secs(3);
const MATRIX_BYTES: usize = 64;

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

struct NamedSeries {
    name: &'static str,
    values: Vec<f64>,
}

impl NamedSeries {
    fn to_json(&self) -> Json {
        if self.values.is_empty() {
            return json!({"n": 0});
        }
        let mut sorted = self.values.clone();
        sorted.sort_by(f64::total_cmp);
        let count = sorted.len();
        let compute_percentile = |fraction: f64| {
            let rank = fraction.mul(count as f64).ceil() as usize;
            let index = rank.max(1).saturating_sub(1).min(count - 1);
            sorted[index]
        };
        json!({
            "n": count,
            "mean": sorted.iter().sum::<f64>() / count as f64,
            "p50": compute_percentile(0.5),
            "p95": compute_percentile(0.95),
            "p99": compute_percentile(0.99),
            "max": sorted[count - 1],
            "min": sorted[0],
        })
    }
}

struct Pass {
    series: Vec<NamedSeries>,
}

impl Pass {
    fn new() -> Self {
        Self { series: Vec::new() }
    }

    fn record(&mut self, name: &'static str, value: f64) {
        if let Some(entry) = self.series.iter_mut().find(|item| item.name == name) {
            entry.values.push(value);
        } else {
            self.series.push(NamedSeries {
                name,
                values: vec![value],
            });
        }
    }
}

struct TickMetrics {
    tick_elapsed: Duration,
    properties_elapsed: Duration,
    worlds_elapsed: Duration,
    modules_elapsed: Duration,
    property_count: usize,
    property_bytes: usize,
    world_bytes: usize,
    module_count: usize,
    transform_bytes: usize,
    color_bytes: usize,
}

fn to_millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn measure_resident_megabytes() -> f64 {
    Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| text.trim().parse::<f64>().ok())
        .map_or(-1.0, |kilobytes| kilobytes / 1024.0)
}

fn pack_floats_le(values: impl IntoIterator<Item = f32>) -> Vec<u8> {
    values.into_iter().flat_map(f32::to_le_bytes).collect()
}

fn apply_scenario_inputs(
    scene: &mut Scene,
    tick: usize,
    scenario: &str,
    duration: Duration,
    has_start: bool,
    has_elapsed: bool,
) -> Result<(), CliError> {
    if scenario != "start" {
        return Ok(());
    }
    if tick == 0 && has_start {
        scene
            .fire("start")
            .map_err(|error| CliError(error.to_string()))?;
    }
    if has_elapsed {
        let elapsed_secs = tick as f64 / TICKS_PER_SECOND as f64;
        let progress = (elapsed_secs / duration.as_secs_f64()).clamp(0.0, 1.0);
        scene
            .set_binding("work_elapsed", Value::Number(progress))
            .map_err(|error| CliError(error.to_string()))?;
    }
    Ok(())
}

fn measure_tick(scene: &mut Scene) -> TickMetrics {
    let tick_start = Instant::now();
    scene.tick(STEP_DURATION);
    let tick_elapsed = tick_start.elapsed();

    let props_start = Instant::now();
    let properties = scene.collect_properties();
    let mut property_bytes = 0usize;
    let mut sink = 0usize;
    for entry in &properties {
        let components = entry.value.to_components();
        property_bytes += entry.pointer.len() + 8 * components.len();
        sink += components.len();
    }
    let properties_elapsed = props_start.elapsed();

    let worlds_start = Instant::now();
    let worlds = pack_floats_le(scene.node_worlds().iter().flat_map(|matrix| matrix.0));
    let worlds_elapsed = worlds_start.elapsed();

    let modules_start = Instant::now();
    let mut module_count = 0usize;
    let mut transform_bytes = 0usize;
    let mut color_bytes = 0usize;
    for generator in scene.generators() {
        let _id = generator.id.clone();
        let _node = generator.node.clone();
        for module in &generator.modules {
            let packed = pack_floats_le(module.transforms.iter().flatten().copied());
            transform_bytes += packed.len();
            color_bytes += module.select_colors().len() * 16;
            sink += packed.len() & 1;
            module_count += 1;
        }
    }
    let modules_elapsed = modules_start.elapsed();
    std::hint::black_box(sink);
    TickMetrics {
        tick_elapsed,
        properties_elapsed,
        worlds_elapsed,
        modules_elapsed,
        property_count: properties.len(),
        property_bytes,
        world_bytes: worlds.len(),
        module_count,
        transform_bytes,
        color_bytes,
    }
}

fn record_metrics(pass: &mut Pass, metrics: &TickMetrics) {
    let tick_ms = to_millis(metrics.tick_elapsed);
    let properties_ms = to_millis(metrics.properties_elapsed);
    let worlds_ms = to_millis(metrics.worlds_elapsed);
    let modules_ms = to_millis(metrics.modules_elapsed);
    pass.record("tick_ms", tick_ms);
    pass.record("pull_properties_ms", properties_ms);
    pass.record("pull_worlds_ms", worlds_ms);
    pass.record("pull_module_transforms_ms", modules_ms);
    pass.record(
        "tick_plus_pull_ms",
        tick_ms + properties_ms + worlds_ms + modules_ms,
    );
    pass.record("property_count", metrics.property_count as f64);
    pass.record("property_bytes", metrics.property_bytes as f64);
    pass.record("world_bytes", metrics.world_bytes as f64);
    pass.record("module_count", metrics.module_count as f64);
    pass.record("module_transform_bytes", metrics.transform_bytes as f64);
    pass.record(
        "module_color_bytes_computed_not_fetched",
        metrics.color_bytes as f64,
    );
    pass.record("instances", (metrics.transform_bytes / MATRIX_BYTES) as f64);
}

fn run_pass(
    scene: &mut Scene,
    ticks: usize,
    scenario: &str,
    duration: Duration,
    record: bool,
) -> Result<Pass, CliError> {
    let mut pass = Pass::new();
    let has_binding = |target: &Scene, name: &str| {
        target
            .collect_bindings()
            .iter()
            .any(|binding| binding.id == name)
    };
    let has_start = has_binding(scene, "start");
    let has_elapsed = has_binding(scene, "work_elapsed");
    for tick in 0..ticks {
        apply_scenario_inputs(scene, tick, scenario, duration, has_start, has_elapsed)?;
        let metrics = measure_tick(scene);
        if record {
            record_metrics(&mut pass, &metrics);
        }
    }
    Ok(pass)
}

fn parse_duration_secs(text: &str, label: &str) -> Result<Duration, CliError> {
    let seconds: f64 = text.parse().map_err(|_| CliError(format!("bad {label}")))?;
    Duration::try_from_secs_f64(seconds).map_err(|_| CliError(format!("bad {label}")))
}

#[expect(
    clippy::print_stdout,
    reason = "benchmark CLI reports measurements to stdout"
)]
fn print_series_report(series: &NamedSeries, summary: &Json) {
    println!("  {:<40} {summary}", series.name);
}

#[expect(
    clippy::print_stdout,
    reason = "benchmark CLI reports measurements to stdout"
)]
fn print_summary_line(manifest: &Path, scenario: &str, cold_load: Duration, warm_load: Duration) {
    println!(
        "sk-bench {} {scenario}: load cold {:.1} ms warm {:.1} ms",
        manifest.display(),
        to_millis(cold_load),
        to_millis(warm_load)
    );
}

struct BenchReport<'a> {
    manifest: &'a Path,
    scenario: &'a str,
    duration: Duration,
    ticks: usize,
    layers: &'a [String],
    cold_load: Duration,
    warm_load: Duration,
    manifest_bytes: usize,
    rss_mb: [f64; 4],
    pass: &'a Pass,
}

fn build_report_doc(report: &BenchReport<'_>) -> Json {
    let mut metrics = Map::new();
    for series in &report.pass.series {
        let summary = series.to_json();
        print_series_report(series, &summary);
        metrics.insert(series.name.to_string(), summary);
    }
    json!({
        "scene": report.manifest.display().to_string(),
        "scenario": report.scenario,
        "seconds": report.duration.as_secs_f64(),
        "ticks": report.ticks,
        "layerStates": report.layers.join(" "),
        "coldLoadMs": to_millis(report.cold_load),
        "warmLoadMs": to_millis(report.warm_load),
        "manifestBytes": report.manifest_bytes,
        "rssMb": {
            "processStart": report.rss_mb[0],
            "afterColdLoad": report.rss_mb[1],
            "afterWarmLoad": report.rss_mb[2],
            "end": report.rss_mb[3],
        },
        "metrics": metrics,
    })
}

fn run(manifest: &Path, out: &Path, seconds_text: &str, spec: &str) -> Result<(), CliError> {
    let duration = parse_duration_secs(seconds_text, "seconds")?;
    let options: HashMap<&str, &str> = spec
        .split(';')
        .filter_map(|item| item.split_once('='))
        .collect();
    let scenario = options.get("scenario").copied().unwrap_or("idle");
    let warmup = match options.get("warmup") {
        Some(text) => parse_duration_secs(text, "warmup")?,
        None => DEFAULT_WARMUP,
    };
    let text = std::fs::read_to_string(manifest)
        .map_err(|error| CliError(format!("{}: {error}", manifest.display())))?;
    let baseline = measure_resident_megabytes();

    let cold_start = Instant::now();
    let mut cold_scene = Scene::from_json(&text).map_err(|error| CliError(error.to_string()))?;
    let cold_load = cold_start.elapsed();
    let after_cold = measure_resident_megabytes();
    let warmup_ticks = (warmup.as_secs_f64() * TICKS_PER_SECOND as f64) as usize;
    run_pass(&mut cold_scene, warmup_ticks, scenario, duration, false)?;
    drop(cold_scene);

    let warm_start = Instant::now();
    let mut scene = Scene::from_json(&text).map_err(|error| CliError(error.to_string()))?;
    let warm_load = warm_start.elapsed();
    let after_warm = measure_resident_megabytes();
    let ticks = (duration.as_secs_f64() * TICKS_PER_SECOND as f64) as usize;
    let pass = run_pass(&mut scene, ticks, scenario, duration, true)?;
    let end = measure_resident_megabytes();
    let layers: Vec<String> = scene
        .collect_layer_states()
        .into_iter()
        .map(|entry| format!("{}={}", entry.layer, entry.state))
        .collect();
    let report = BenchReport {
        manifest,
        scenario,
        duration,
        ticks,
        layers: &layers,
        cold_load,
        warm_load,
        manifest_bytes: text.len(),
        rss_mb: [baseline, after_cold, after_warm, end],
        pass: &pass,
    };
    let doc = build_report_doc(&report);
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| CliError(format!("{}: {error}", parent.display())))?;
    }
    std::fs::write(out, doc.to_string())
        .map_err(|error| CliError(format!("{}: {error}", out.display())))?;
    print_summary_line(manifest, scenario, cold_load, warm_load);
    Ok(())
}

fn main() -> Result<(), CliError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [manifest, out, seconds, rest @ ..] => run(
            Path::new(manifest),
            Path::new(out),
            seconds,
            rest.first().map_or("", String::as_str),
        ),
        _ => Err(CliError(
            "usage: sk-bench <manifest.json> <out.json> <seconds> [scenario=idle|start;warmup=<s>]"
                .to_string(),
        )),
    }
}
