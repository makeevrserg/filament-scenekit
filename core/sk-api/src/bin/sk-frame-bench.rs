use std::process::ExitCode;
use std::time::Instant;

use prost::Message;
use sk_api::Session;
use sk_api::v1::{Command, Fire, Frame, SetNumber, command::Action};

const DT_SECONDS: f32 = 1.0 / 60.0;
const TICKS_PER_SECOND: usize = 60;
const WARMUP_TICKS: usize = 180;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [manifest, seconds, rest @ ..] = args.as_slice() else {
        eprintln!("usage: sk-frame-bench <manifest.json> <seconds> [start]");
        return ExitCode::FAILURE;
    };
    match run(manifest, seconds, rest.first().is_some_and(|s| s == "start")) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(manifest: &str, seconds: &str, start: bool) -> Result<(), String> {
    let json = std::fs::read_to_string(manifest).map_err(|e| format!("{manifest}: {e}"))?;
    let seconds: f64 = seconds.parse().map_err(|e| format!("seconds: {e}"))?;
    let mut session = Session::load(json).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    let mut message = Vec::new();
    for _ in 0..WARMUP_TICKS {
        session.tick(DT_SECONDS);
        session.frame(false, &mut data);
    }
    session.apply(Command { action: Some(Action::Reset(Default::default())) })?;
    let ticks = (seconds * TICKS_PER_SECOND as f64) as usize;
    let mut series: [Vec<f64>; 6] = Default::default();
    let mut checked = false;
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
        let frame = session.frame(false, &mut data);
        let t2 = Instant::now();
        message.clear();
        frame.encode(&mut message).map_err(|e| e.to_string())?;
        let t3 = Instant::now();
        let decoded = Frame::decode(message.as_slice()).map_err(|e| e.to_string())?;
        let t4 = Instant::now();
        if !checked {
            if decoded != frame {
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
    Ok(())
}

fn ms(from: Instant, to: Instant) -> f64 {
    (to - from).as_secs_f64() * 1e3
}
