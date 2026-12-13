use prost::Message;
use sk_api::session::model::{Session, SessionError};
use sk_api::v1::command::Action;
use sk_api::v1::{Command, Fire, Frame, Reset, SceneDescription, SetMotion, SetNumber};
use std::error::Error;
use std::ops::Mul;
use std::time::{Duration, Instant};
use thiserror::Error;

const DT: Duration = Duration::from_nanos(16_666_667);
const TICKS_PER_SECOND: usize = 60;
const WARMUP_TICKS: usize = 180;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const SERIES_NAMES: [&str; 6] = [
    "tick_ms",
    "frame_build_ms",
    "encode_ms",
    "prost_decode_ms",
    "frame_bytes",
    "message_bytes",
];

#[derive(Debug, Error)]
enum CliError {
    #[error("usage: sk-frame-bench <manifest.json> <seconds> [start] [dump] [motion]")]
    Usage,
    #[error("{path}: {source}")]
    ReadManifest {
        path: String,
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("seconds: {source}")]
    ParseSeconds {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error("protobuf encode failed: {source}")]
    EncodeProto {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("protobuf decode failed: {source}")]
    DecodeProto {
        #[source]
        source: Box<dyn Error + Send + Sync>,
    },
    #[error("frame does not survive an encode/decode round trip")]
    FrameRoundTrip,
    #[error("description does not survive an encode/decode round trip")]
    DescriptionRoundTrip,
}

struct BenchState {
    message: Vec<u8>,
    content: Vec<u8>,
    series: [Vec<f64>; 6],
    checked: bool,
    checksum: u64,
    data_checksum: u64,
    content_checksum: u64,
    changed_frames: usize,
    changed_nodes: usize,
    module_updates: usize,
    slowest_tick_index: usize,
    slowest_tick_ms: f64,
}

fn compute_elapsed_ms(from: Instant, to: Instant) -> f64 {
    to.duration_since(from).as_secs_f64() * 1e3
}

fn compute_fnv1a(seed: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(seed, |hash, byte| {
        let mixed = hash ^ u64::from(*byte);
        mixed.wrapping_mul(FNV_PRIME)
    })
}

fn write_content_bytes(frame: &Frame, out: &mut Vec<u8>) {
    out.clear();
    out.extend_from_slice(&frame.time.to_le_bytes());
    out.extend_from_slice(&frame.node_visible);
    for property in &frame.properties {
        property.encode_raw(out);
    }
    for event in &frame.events {
        out.extend_from_slice(event.name.as_bytes());
    }
    for generator in &frame.generators {
        for module in &generator.modules {
            out.extend_from_slice(&module.count.to_le_bytes());
            if let Some(span) = &module.transforms {
                span.encode_raw(out);
            }
            if let Some(span) = &module.colors {
                span.encode_raw(out);
            }
        }
    }
    for lsystem in &frame.lsystems {
        out.extend_from_slice(&lsystem.epoch.to_le_bytes());
        if let Some(pulses) = &lsystem.pulses {
            pulses.encode_raw(out);
        }
    }
}

#[expect(
    clippy::print_stdout,
    reason = "CLI benchmark writes formatted metrics to stdout"
)]
fn write_line(line: &str) {
    println!("{line}");
}

fn measure_description(session: &Session, dump: bool) -> Result<(), CliError> {
    let t0 = Instant::now();
    let description = session.build_description();
    let t1 = Instant::now();
    let mut bytes = Vec::new();
    description
        .encode(&mut bytes)
        .map_err(|error| CliError::EncodeProto {
            source: Box::new(error),
        })?;
    let t2 = Instant::now();
    let decode_result = SceneDescription::decode(bytes.as_slice());
    let decoded = decode_result.map_err(|error| CliError::DecodeProto {
        source: Box::new(error),
    })?;
    let t3 = Instant::now();
    if decoded != description {
        return Err(CliError::DescriptionRoundTrip);
    }
    write_line(&format!(
        "description_bytes={} build_ms={:.4} encode_ms={:.4} decode_ms={:.4}",
        bytes.len(),
        compute_elapsed_ms(t0, t1),
        compute_elapsed_ms(t1, t2),
        compute_elapsed_ms(t2, t3),
    ));
    if dump {
        write_line(&format!("{description:#?}"));
    }
    Ok(())
}

fn apply_start_tick(session: &mut Session, tick: usize, ticks: usize) {
    if tick == 0 {
        let fire = Command {
            action: Some(Action::Fire(Fire {
                id: "start".to_string(),
            })),
        };
        if let Err(_error) = session.apply(fire) {}
    }
    let progress = tick as f64 / ticks as f64;
    let set = Command {
        action: Some(Action::SetNumber(SetNumber {
            id: "work_elapsed".to_string(),
            value: progress.clamp(0.0, 1.0),
        })),
    };
    if let Err(_error) = session.apply(set) {}
}

fn report_bench(state: &mut BenchState) {
    for (name, values) in SERIES_NAMES.iter().zip(state.series.iter_mut()) {
        values.sort_by(f64::total_cmp);
        let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
        let p95_pos = (values.len() as f64).mul(0.95).ceil() as usize;
        let p95 = values
            .get(p95_pos.saturating_sub(1))
            .copied()
            .unwrap_or(0.0);
        let max = values.last().copied().unwrap_or(0.0);
        write_line(&format!(
            "{name:<16} n={:<5} mean={mean:10.4} p95={p95:10.4} max={max:10.4}",
            values.len(),
        ));
    }
    write_line(&format!("frame_checksum   {:016x}", state.checksum));
    write_line(&format!("data_checksum    {:016x}", state.data_checksum));
    write_line(&format!("content_checksum {:016x}", state.content_checksum));
    write_line(&format!(
        "changed_frames={} changed_nodes={} module_updates={}",
        state.changed_frames, state.changed_nodes, state.module_updates,
    ));
    write_line(&format!(
        "slowest_tick     index={} ms={:.4}",
        state.slowest_tick_index, state.slowest_tick_ms,
    ));
}

fn step_bench_tick(
    session: &mut Session,
    tick: usize,
    ticks: usize,
    start: bool,
    state: &mut BenchState,
) -> Result<(), CliError> {
    if start {
        apply_start_tick(session, tick, ticks);
    }
    let t0 = Instant::now();
    session.tick(DT);
    let t1 = Instant::now();
    let published = session.update_frame(false);
    let t2 = Instant::now();
    let frame = published.frame;
    let data = published.data;
    state.changed_frames += usize::from(published.changed);
    state.changed_nodes += frame.changed_nodes.len();
    state.module_updates += frame
        .generators
        .iter()
        .flat_map(|generator| &generator.modules)
        .filter(|module| module.revision == frame.revision)
        .count();
    state.message.clear();
    frame
        .encode(&mut state.message)
        .map_err(|error| CliError::EncodeProto {
            source: Box::new(error),
        })?;
    let t3 = Instant::now();
    let decode_result = Frame::decode(state.message.as_slice());
    let decoded = decode_result.map_err(|error| CliError::DecodeProto {
        source: Box::new(error),
    })?;
    let t4 = Instant::now();
    state.checksum = compute_fnv1a(compute_fnv1a(state.checksum, &state.message), data);
    state.data_checksum = compute_fnv1a(state.data_checksum, data);
    write_content_bytes(frame, &mut state.content);
    state.content_checksum = compute_fnv1a(state.content_checksum, &state.content);
    let tick_ms = compute_elapsed_ms(t0, t1);
    if tick_ms > state.slowest_tick_ms {
        state.slowest_tick_index = tick;
        state.slowest_tick_ms = tick_ms;
    }
    if !state.checked {
        if decoded != *frame {
            return Err(CliError::FrameRoundTrip);
        }
        state.checked = true;
    }
    let sample = [
        tick_ms,
        compute_elapsed_ms(t1, t2),
        compute_elapsed_ms(t2, t3),
        compute_elapsed_ms(t3, t4),
        (state.message.len() + data.len()) as f64,
        state.message.len() as f64,
    ];
    for (slot, value) in state.series.iter_mut().zip(sample) {
        slot.push(value);
    }
    Ok(())
}

fn run_tick_loop(session: &mut Session, ticks: usize, start: bool) -> Result<(), CliError> {
    let mut state = BenchState {
        message: Vec::new(),
        content: Vec::new(),
        series: std::array::from_fn(|_| Vec::new()),
        checked: false,
        checksum: FNV_OFFSET,
        data_checksum: FNV_OFFSET,
        content_checksum: FNV_OFFSET,
        changed_frames: 0,
        changed_nodes: 0,
        module_updates: 0,
        slowest_tick_index: 0,
        slowest_tick_ms: 0.0,
    };
    for tick in 0..ticks {
        step_bench_tick(session, tick, ticks, start, &mut state)?;
    }
    report_bench(&mut state);
    Ok(())
}

fn run(
    manifest: &str,
    seconds: &str,
    start: bool,
    dump: bool,
    motion: bool,
) -> Result<(), CliError> {
    let json = std::fs::read_to_string(manifest).map_err(|error| CliError::ReadManifest {
        path: manifest.to_string(),
        source: Box::new(error),
    })?;
    let seconds: f64 = seconds.parse().map_err(|error| CliError::ParseSeconds {
        source: Box::new(error),
    })?;
    let loading = Instant::now();
    let mut session = Session::load(&json)?;
    let loaded = Instant::now();
    let reloaded = Session::load(&json)?;
    write_line(&format!(
        "manifest_bytes={} load_ms={:.3} reload_ms={:.3}",
        json.len(),
        compute_elapsed_ms(loading, loaded),
        compute_elapsed_ms(loaded, Instant::now()),
    ));
    drop(reloaded);
    measure_description(&session, dump)?;
    if motion {
        let datablocks = (0..session.build_description().datablocks.len() as u32).collect();
        let enabling = Instant::now();
        session.apply(Command {
            action: Some(Action::SetMotion(SetMotion { datablocks })),
        })?;
        write_line(&format!(
            "motion_ms={:.3}",
            compute_elapsed_ms(enabling, Instant::now()),
        ));
    }
    for _ in 0..WARMUP_TICKS {
        session.tick(DT);
        session.update_frame(false);
    }
    let resetting = Instant::now();
    session.apply(Command {
        action: Some(Action::Reset(Reset {})),
    })?;
    write_line(&format!(
        "reset_ms={:.3}",
        compute_elapsed_ms(resetting, Instant::now()),
    ));
    let ticks = (seconds * TICKS_PER_SECOND as f64) as usize;
    run_tick_loop(&mut session, ticks, start)
}

fn main() -> Result<(), CliError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [manifest, seconds, rest @ ..] = args.as_slice() else {
        return Err(CliError::Usage);
    };
    let has_flag = |name: &str| rest.iter().any(|option| option == name);
    run(
        manifest,
        seconds,
        has_flag("start"),
        has_flag("dump"),
        has_flag("motion"),
    )
}
