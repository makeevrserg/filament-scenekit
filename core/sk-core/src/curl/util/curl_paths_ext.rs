use crate::curl::model::{
    CurlCache, CurlMotion, CurlPaths, ResolvedPaths, SegmentSplit, TraceSegment,
};
use crate::curl::util::{STEP, compute_velocity};
use crate::manifest::model::Curl;
use crate::math::model::Vec3;
use crate::math::util::{add, mul, normalize};
use crate::noise::api::Noise;
use crate::parallel::model::WorkerPool;
use crate::scene::model::Instance;
use std::ops::Sub as _;

const SCALE_TOLERANCE: f32 = 0.005;
const REFRESH_BUDGET: usize = 48;
const PARALLEL_TRACE_POINTS: usize = 256;
const SEGMENTS_PER_TRACER: usize = 2;

fn count_missing_points(path: &[Vec3], ended: bool, motion: &Option<CurlMotion>) -> usize {
    match motion {
        Some(motion) if !ended => motion.points.saturating_sub(path.len()),
        _ => 0,
    }
}

fn extend_path(
    noise: &impl Noise,
    params: &Curl,
    scale: f32,
    path: &mut Vec<Vec3>,
    ended: &mut bool,
    points: usize,
) {
    while !*ended && path.len() < points {
        let last = path[path.len() - 1];
        match normalize(compute_velocity(noise, params, scale, last)) {
            Some(dir) => path.push(add(last, mul(dir, STEP))),
            None => *ended = true,
        }
    }
}

fn build_paths_key(params: &Curl, count: usize) -> [u32; 4] {
    [
        params.seed as u32,
        params.octaves,
        params.roughness.to_bits(),
        count as u32,
    ]
}

fn build_curl_paths(key: [u32; 4], scale: f32, instances: &[Instance]) -> CurlPaths {
    let count = instances.len();
    let paths = instances
        .iter()
        .map(|instance| vec![instance.rest])
        .collect();
    CurlPaths {
        key,
        scales: vec![scale; count],
        paths,
        ended: vec![false; count],
        motions: Vec::new(),
        cursor: 0,
    }
}

pub(crate) fn ensure_curl_paths<'a>(
    cache: &'a mut CurlCache,
    params: &Curl,
    instances: &[Instance],
) -> ResolvedPaths<'a> {
    let key = build_paths_key(params, instances.len());
    cache.wobble = None;
    let is_rebuilt = match &cache.paths {
        Some(existing) if existing.key == key => false,
        _ => {
            cache.paths = None;
            true
        }
    };
    let paths = cache
        .paths
        .get_or_insert_with(|| build_curl_paths(key, params.scale, instances));
    ResolvedPaths { paths, is_rebuilt }
}

impl<'a> TraceSegment<'a> {
    fn count_missing(&self) -> usize {
        self.paths
            .iter()
            .zip(self.ended.iter())
            .zip(self.motions)
            .map(|((path, &ended), motion)| count_missing_points(path, ended, motion))
            .sum()
    }

    fn compute_share_end(&self, share: usize) -> usize {
        let mut work = 0;
        for (index, ((path, &ended), motion)) in self
            .paths
            .iter()
            .zip(self.ended.iter())
            .zip(self.motions)
            .enumerate()
        {
            work += count_missing_points(path, ended, motion);
            if work >= share {
                return index + 1;
            }
        }
        self.paths.len()
    }

    fn split_at(self, cut: usize) -> SegmentSplit<'a> {
        let (scales, rest_scales) = self.scales.split_at(cut);
        let (paths, rest_paths) = self.paths.split_at_mut(cut);
        let (ended, rest_ended) = self.ended.split_at_mut(cut);
        let (motions, rest_motions) = self.motions.split_at(cut);
        SegmentSplit {
            head: TraceSegment {
                scales,
                paths,
                ended,
                motions,
            },
            tail: TraceSegment {
                scales: rest_scales,
                paths: rest_paths,
                ended: rest_ended,
                motions: rest_motions,
            },
        }
    }

    fn split_by_work(self, share: usize) -> Vec<TraceSegment<'a>> {
        let mut segments = Vec::new();
        let mut rest = self;
        loop {
            let cut = rest.compute_share_end(share);
            if cut >= rest.paths.len() {
                segments.push(rest);
                return segments;
            }
            let split = rest.split_at(cut);
            segments.push(split.head);
            rest = split.tail;
        }
    }

    fn extend(self, noise: &impl Noise, params: &Curl) {
        let tracks = self
            .paths
            .iter_mut()
            .zip(self.ended.iter_mut())
            .zip(self.scales)
            .zip(self.motions);
        for (((path, ended), &scale), motion) in tracks {
            if let Some(motion) = motion {
                extend_path(noise, params, scale, path, ended, motion.points);
            }
        }
    }
}

impl CurlPaths {
    pub(crate) fn is_ready_for_motion(&self, params: &Curl, count: usize, points: usize) -> bool {
        if self.key != build_paths_key(params, count) {
            return false;
        }
        let is_scale_valid = self.scales.iter().all(|&traced| {
            params.scale.sub(traced).abs() <= SCALE_TOLERANCE * traced.abs().max(1e-6)
        });
        if !is_scale_valid {
            return false;
        }
        self.paths
            .iter()
            .zip(&self.ended)
            .all(|(path, &ended)| ended || path.len() >= points)
    }

    pub(crate) fn refresh(&mut self, scale: f32, instances: &[Instance]) -> bool {
        let count = self.paths.len();
        let mut budget = REFRESH_BUDGET;
        for step in 0..count {
            if budget == 0 {
                break;
            }
            let index = (self.cursor + step) % count;
            let traced = self.scales[index];
            if scale.sub(traced).abs() > SCALE_TOLERANCE * traced.abs().max(1e-6) {
                self.scales[index] = scale;
                self.paths[index].clear();
                self.paths[index].push(instances[index].rest);
                self.ended[index] = false;
                self.cursor = (index + 1) % count;
                budget -= 1;
            }
        }
        budget < REFRESH_BUDGET
    }

    pub(crate) fn trace(&mut self, noise: &impl Noise, params: &Curl, workers: &WorkerPool) {
        let whole = TraceSegment {
            scales: &self.scales,
            paths: &mut self.paths,
            ended: &mut self.ended,
            motions: &self.motions,
        };
        let missing = whole.count_missing();
        if missing < PARALLEL_TRACE_POINTS {
            whole.extend(noise, params);
            return;
        }
        let tracers = workers.count();
        if tracers < 2 {
            whole.extend(noise, params);
            return;
        }
        let share = missing.div_ceil(tracers * SEGMENTS_PER_TRACER);
        let segments = whole.split_by_work(share);
        workers.drain_vec(segments, |segment| segment.extend(noise, params));
    }
}
