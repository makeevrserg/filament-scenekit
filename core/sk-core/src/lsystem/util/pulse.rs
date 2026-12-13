use crate::lsystem::model::{Emitter, LivePulse, Pulse, PulseTable};
use crate::noise::util::hash01;
use std::collections::VecDeque;

pub(crate) fn build_empty_emitter() -> Emitter {
    Emitter {
        live: VecDeque::new(),
        next: None,
        emitted: 0,
        table: None,
    }
}

pub(crate) fn advance_emitter(emitter: &mut Emitter, pulse: Option<&Pulse>, time: f64, reach: f32) {
    let Some(settings) = pulse.filter(|config| config.enabled && config.emit) else {
        emitter.live.clear();
        emitter.next = None;
        emitter.table = None;
        return;
    };
    let mut next = emitter.next.unwrap_or(time as f32 as f64);
    while next as f32 <= time as f32 && settings.rate > 0.0 {
        let speed_jitter = f64::from(hash01(settings.seed, emitter.emitted, 0x5eed)) * 2.0 - 1.0;
        let rate_jitter = f64::from(hash01(settings.seed, emitter.emitted, 0x4a7e)) * 2.0 - 1.0;
        let speed = settings.speed * (1.0 + settings.speed_jitter * speed_jitter);
        let route = hash01(settings.seed, emitter.emitted, 0x7007);
        emitter.live.push_back(LivePulse {
            born: next,
            speed,
            route,
        });
        let interval = (1.0 + settings.rate_jitter * rate_jitter) / settings.rate;
        emitter.emitted += 1;
        next = f64::from(next as f32 + interval.max(1e-3) as f32);
    }
    emitter.next = Some(next);
    let limit = f64::from(reach) + settings.length + settings.tail;
    emitter
        .live
        .retain(|entry| (time - entry.born) * entry.speed <= limit);
    let capacity = settings.capacity.max(1) as usize;
    while emitter.live.len() > capacity {
        emitter.live.pop_front();
    }
    let color = settings
        .color
        .map(|channel| (channel * settings.intensity) as f32);
    let mut rows = Vec::with_capacity(emitter.live.len() * 8);
    for entry in &emitter.live {
        rows.extend([
            ((time - entry.born) * entry.speed) as f32,
            entry.route,
            0.0,
            1.0,
            color[0],
            color[1],
            color[2],
            0.0,
        ]);
    }
    emitter.table = Some(PulseTable {
        count: emitter.live.len() as u32,
        rows,
        capacity: settings.capacity,
        length: settings.length as f32,
        tail: settings.tail as f32,
        spread: settings.spread as f32,
    });
}
