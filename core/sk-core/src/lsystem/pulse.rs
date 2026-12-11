use std::collections::VecDeque;

use super::recipe::Pulse;
use crate::noise::hash01;

#[derive(Debug, Clone, Default)]
pub struct PulseTable {
    pub rows: Vec<f32>,
    pub count: u32,
    pub capacity: u32,
    pub length: f32,
    pub tail: f32,
    pub spread: f32,
}

#[derive(Debug, Clone, Copy)]
struct Live {
    born: f64,
    speed: f64,
    route: f32,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Emitter {
    live: VecDeque<Live>,
    next: Option<f64>,
    emitted: u64,
    table: Option<PulseTable>,
}

impl Emitter {
    pub(crate) fn advance(&mut self, pulse: Option<&Pulse>, time: f64, reach: f32) {
        let Some(p) = pulse.filter(|p| p.enabled && p.emit) else {
            self.live.clear();
            self.next = None;
            self.table = None;
            return;
        };
        let mut next = self.next.unwrap_or(time as f32 as f64);
        while next as f32 <= time as f32 && p.rate > 0.0 {
            let jitter = |salt: u64| f64::from(hash01(p.seed, self.emitted, salt)) * 2.0 - 1.0;
            let speed = p.speed * (1.0 + p.speed_jitter * jitter(0x5eed));
            let route = hash01(p.seed, self.emitted, 0x7007);
            self.live.push_back(Live { born: next, speed, route });
            let interval = (1.0 + p.rate_jitter * jitter(0x4a7e)) / p.rate;
            self.emitted += 1;
            next = f64::from(next as f32 + interval.max(1e-3) as f32);
        }
        self.next = Some(next);
        let limit = f64::from(reach) + p.length + p.tail;
        self.live.retain(|l| (time - l.born) * l.speed <= limit);
        let capacity = p.capacity.max(1) as usize;
        while self.live.len() > capacity {
            self.live.pop_front();
        }
        let color = p.color.map(|c| (c * p.intensity) as f32);
        let mut rows = Vec::with_capacity(self.live.len() * 8);
        for l in &self.live {
            rows.extend([((time - l.born) * l.speed) as f32, l.route, 0.0, 1.0, color[0], color[1], color[2], 0.0]);
        }
        self.table = Some(PulseTable {
            count: self.live.len() as u32,
            rows,
            capacity: p.capacity,
            length: p.length as f32,
            tail: p.tail as f32,
            spread: p.spread as f32,
        });
    }

    pub(crate) fn table(&self) -> Option<&PulseTable> {
        self.table.as_ref()
    }
}
