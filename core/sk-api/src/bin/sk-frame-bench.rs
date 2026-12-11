use std::process::ExitCode;
use std::time::Instant;

use prost::Message;
use sk_api::Session;
use sk_api::v1::{Command, Fire, Frame, SceneDescription, SetMotion, SetNumber, command::Action};

const DT_SECONDS: f32 = 1.0 / 60.0;
const TICKS_PER_SECOND: usize = 60;
const WARMUP_TICKS: usize = 180;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [manifest, seconds, rest @ ..] = args.as_slice() else {
        eprintln!("usage: sk-frame-bench <manifest.json> <seconds> [start] [dump] [motion]");
        return ExitCode::FAILURE;
    };
    let has = |name: &str| rest.iter().any(|option| option == name);
    match run(manifest, seconds, has("start"), has("dump"), has("motion")) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(manifest: &str, seconds: &str, start: bool, dump: bool, motion: bool) -> Result<(), String> {
    let json = std::fs::read_to_string(manifest).map_err(|e| format!("{manifest}: {e}"))?;
    let seconds: f64 = seconds.parse().map_err(|e| format!("seconds: {e}"))?;
    let loading = Instant::now();
    let mut session = Session::load(&json).map_err(|e| e.to_string())?;
    let loaded = Instant::now();
    let reloaded = Session::load(&json).map_err(|e| e.to_string())?;
    println!("manifest_bytes={} load_ms={:.3} reload_ms={:.3}", json.len(), ms(loading, loaded), ms(loaded, Instant::now()));
    drop(reloaded);
    measure_description(&session, dump)?;
    if motion {
        let datablocks = (0..session.build_description().datablocks.len() as u32).collect();
        let enabling = Instant::now();
        session.apply(Command { action: Some(Action::SetMotion(SetMotion { datablocks })) })?;
        println!("motion_ms={:.3}", ms(enabling, Instant::now()));
    }
    let mut message = Vec::new();
    for _ in 0..WARMUP_TICKS {
        session.tick(DT_SECONDS);
        session.update_frame(false);
    }
    let resetting = Instant::now();
    session.apply(Command { action: Some(Action::Reset(Default::default())) })?;
    println!("reset_ms={:.3}", ms(resetting, Instant::now()));
    let ticks = (seconds * TICKS_PER_SECOND as f64) as usize;
    let mut series: [Vec<f64>; 6] = Default::default();
    let mut checked = false;
    let mut checksum = FNV_OFFSET;
    let mut data_checksum = FNV_OFFSET;
    let mut content_checksum = FNV_OFFSET;
    let mut content = Vec::new();
    let mut changed_frames = 0;
    let mut changed_nodes = 0;
    let mut module_updates = 0;
    let mut slowest_tick = (0, 0.0);
    for tick in 0..ticks {
        if start {
            if tick == 0 {
                let _ = session.apply(Command { action: Some(Action::Fire(Fire { id: "start".into() })) });
            }
            let value = (tick as f64 / ticks as f64).clamp(0.0, 1.0);
            let _ = session.apply(Command { action: Some(Action::SetNumber(SetNumber { id: "work_elapsed".into(), value })) });
        }
        let t0 = Instant::now();
        session.tick(DT_SECONDS);
        let t1 = Instant::now();
        let published = session.update_frame(false);
        let t2 = Instant::now();
        let frame = published.frame;
        let data = published.data;
        changed_frames += usize::from(published.changed);
        changed_nodes += frame.changed_nodes.len();
        module_updates += frame.generators.iter().flat_map(|generator| &generator.modules).filter(|module| module.revision == frame.revision).count();
        message.clear();
        frame.encode(&mut message).map_err(|e| e.to_string())?;
        let t3 = Instant::now();
        let decoded = Frame::decode(message.as_slice()).map_err(|e| e.to_string())?;
        let t4 = Instant::now();
        checksum = fnv1a(fnv1a(checksum, &message), data);
        data_checksum = fnv1a(data_checksum, data);
        content_bytes(frame, &mut content);
        content_checksum = fnv1a(content_checksum, &content);
        if ms(t0, t1) > slowest_tick.1 {
            slowest_tick = (tick, ms(t0, t1));
        }
        if !checked {
            if decoded != *frame {
                return Err("frame does not survive an encode/decode round trip".into());
            }
            checked = true;
        }
        for (slot, value) in series.iter_mut().zip([ms(t0, t1), ms(t1, t2), ms(t2, t3), ms(t3, t4), (message.len() + data.len()) as f64, message.len() as f64]) {
            slot.push(value);
        }
    }
    for (name, values) in ["tick_ms", "frame_build_ms", "encode_ms", "prost_decode_ms", "frame_bytes", "message_bytes"].iter().zip(series.iter_mut()) {
        values.sort_by(f64::total_cmp);
        let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
        let p95 = values.get(((values.len() as f64 * 0.95).ceil() as usize).saturating_sub(1)).copied().unwrap_or(0.0);
        let max = values.last().copied().unwrap_or(0.0);
        println!("{name:<16} n={:<5} mean={mean:10.4} p95={p95:10.4} max={max:10.4}", values.len());
    }
    println!("frame_checksum   {checksum:016x}");
    println!("data_checksum    {data_checksum:016x}");
    println!("content_checksum {content_checksum:016x}");
    println!("changed_frames={changed_frames} changed_nodes={changed_nodes} module_updates={module_updates}");
    println!("slowest_tick     index={} ms={:.4}", slowest_tick.0, slowest_tick.1);
    Ok(())
}

fn measure_description(session: &Session, dump: bool) -> Result<(), String> {
    let t0 = Instant::now();
    let description = session.build_description();
    let t1 = Instant::now();
    let mut bytes = Vec::new();
    description.encode(&mut bytes).map_err(|e| e.to_string())?;
    let t2 = Instant::now();
    let decoded = SceneDescription::decode(bytes.as_slice()).map_err(|e| e.to_string())?;
    let t3 = Instant::now();
    if decoded != description {
        return Err("description does not survive an encode/decode round trip".into());
    }
    println!("description_bytes={} build_ms={:.4} encode_ms={:.4} decode_ms={:.4}", bytes.len(), ms(t0, t1), ms(t1, t2), ms(t2, t3));
    if dump {
        println!("{description:#?}");
    }
    Ok(())
}

fn content_bytes(frame: &Frame, out: &mut Vec<u8>) {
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

fn fnv1a(seed: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(seed, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME))
}

fn ms(from: Instant, to: Instant) -> f64 {
    (to - from).as_secs_f64() * 1e3
}
