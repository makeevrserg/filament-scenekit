use crate::manifest::{Curl, Drive};
use crate::math::{Quat, Vec3, add, length, lerp, mul, normalize, smoothstep, sub};
use crate::noise::{Noise, fbm, hash01, seed_offset};
use crate::parallel;
use crate::scene::{Context, Instance};

pub(crate) const STEP: f32 = 0.05;
const INTRO_SECONDS: f32 = 0.3;
pub(crate) const LIFE_CYCLE_MAX_CLONES: usize = 20000;
const WOBBLE_GAIN: f32 = 0.15;
const DAMPING: [(f32, f32); 8] =
    [(0.0, 1.0), (0.1, 0.922), (0.2, 0.784), (0.3, 0.678), (0.4, 0.609), (0.6, 0.535), (0.8, 0.5), (1.0, 0.481)];
const SCALE_TOLERANCE: f32 = 0.005;
const REFRESH_BUDGET: usize = 48;
const PARALLEL_TRACE_POINTS: usize = 256;
const SEGMENTS_PER_TRACER: usize = 2;

#[derive(Clone)]
pub(crate) enum CurlCache {
    Paths(CurlPaths),
    Wobble(WobbleFields),
}

#[derive(Clone)]
pub(crate) struct CurlPaths {
    key: [u32; 4],
    scales: Vec<f32>,
    paths: Vec<Vec<Vec3>>,
    ended: Vec<bool>,
    motions: Vec<Option<Motion>>,
    cursor: usize,
}

#[derive(Clone)]
pub(crate) struct WobbleFields {
    key: (u64, u32, u32, usize),
    rest: Vec<Option<Vec3>>,
    stations: Vec<(Vec3, Vec3)>,
}

#[derive(Clone, Copy)]
struct Motion {
    fade: f32,
    arc: f32,
    points: usize,
}

struct Segment<'a> {
    scales: &'a [f32],
    paths: &'a mut [Vec<Vec3>],
    ended: &'a mut [bool],
    motions: &'a [Option<Motion>],
}

pub(crate) fn apply(ctx: &Context, params: &Curl, instances: &mut [Instance], weights: &[f32], cache: &mut Option<CurlCache>) {
    if instances.len() > LIFE_CYCLE_MAX_CLONES {
        wobble(ctx, params, instances, weights, wobble_fields(cache, params, instances.len()));
        return;
    }
    let key = cache_key(params, instances.len());
    let steps = (params.travel.abs() / STEP).ceil() as usize;
    if !matches!(cache, Some(CurlCache::Paths(c)) if c.key == key) {
        let n = instances.len();
        let paths = instances.iter().map(|it| vec![it.rest]).collect();
        *cache = Some(CurlCache::Paths(CurlPaths { key, scales: vec![params.scale; n], paths, ended: vec![false; n], motions: Vec::new(), cursor: 0 }));
    }
    let Some(CurlCache::Paths(built)) = cache else { unreachable!("curl paths are built above") };
    built.refresh(params.scale, instances);
    let intro = smoothstep(ctx.time as f32 / INTRO_SECONDS);
    let (drive_time, phase) = match params.drive {
        Drive::Auto => (ctx.time, 0.0),
        Drive::Manual => (0.0, params.phase),
    };
    let loop_period = if params.loop_period.abs() > 1e-6 { params.loop_period as f64 } else { 1.0 };
    let looping = params.mode == "loop";
    let compute_motion = |index: usize| {
        let i = index as u64;
        let laps = compute_laps(params, i);
        let u = ((phase + params.birth_spread * hash01(params.seed, i, 1)) as f64
            + drive_time * params.time_scale as f64 * laps as f64 / loop_period)
            .rem_euclid(1.0) as f32;
        let (fade, arc) = if looping {
            (1.0, params.travel * params.life * (1.0 - (std::f32::consts::TAU * u).cos()) / 4.0)
        } else if params.life > 0.0 && u < params.life {
            let age = u / params.life;
            (ramp(age, params.fade_in) * ramp(1.0 - age, params.fade_out), params.travel * u)
        } else {
            (0.0, 0.0)
        };
        let needed = if arc > 0.0 { (arc / STEP).floor() as usize + 2 } else { 2 };
        let is_drawn = intro > 0.0 && fade > 0.0;
        Motion { fade, arc, points: if is_drawn { needed.min(steps + 1) } else { 0 } }
    };
    built.motions.clear();
    built.motions.extend(instances.iter().zip(weights).map(|(it, &w)| (w != 0.0).then(|| compute_motion(it.index))));
    built.trace(ctx.noise, params);
    let axis = align_axis(&params.align_axis);
    let traced = built.paths.iter().zip(&built.motions);
    for ((it, &w), (path, motion)) in instances.iter_mut().zip(weights).zip(traced) {
        let Some(motion) = motion else { continue };
        it.scale = mul(it.scale, lerp(1.0, motion.fade, w) * intro);
        if motion.points == 0 {
            continue;
        }
        let (point, tangent) = sample(&path[..path.len().min(steps + 1)], motion.arc);
        it.position = add(it.position, mul(sub(point, it.rest), params.follow * w));
        if params.align > 0.0
            && let Some(dir) = tangent
        {
            it.rotation = slerp_identity(Quat::from_to(axis, dir), (params.align * w).min(1.0)).mul(it.rotation);
        }
    }
}

impl CurlPaths {
    fn refresh(&mut self, scale: f32, instances: &[Instance]) -> bool {
        let n = self.paths.len();
        let mut budget = REFRESH_BUDGET;
        for k in 0..n {
            if budget == 0 {
                break;
            }
            let i = (self.cursor + k) % n;
            let traced = self.scales[i];
            if (scale - traced).abs() > SCALE_TOLERANCE * traced.abs().max(1e-6) {
                self.scales[i] = scale;
                self.paths[i].clear();
                self.paths[i].push(instances[i].rest);
                self.ended[i] = false;
                self.cursor = (i + 1) % n;
                budget -= 1;
            }
        }
        budget < REFRESH_BUDGET
    }

    fn trace(&mut self, noise: &impl Noise, params: &Curl) {
        let whole = Segment { scales: &self.scales, paths: &mut self.paths, ended: &mut self.ended, motions: &self.motions };
        let missing = whole.count_missing();
        if missing < PARALLEL_TRACE_POINTS {
            whole.extend(noise, params);
            return;
        }
        let tracers = parallel::count_workers();
        if tracers < 2 {
            whole.extend(noise, params);
            return;
        }
        let segments = whole.split_by_work(missing.div_ceil(tracers * SEGMENTS_PER_TRACER));
        parallel::drain(tracers, segments.into_iter(), |segment| segment.extend(noise, params));
    }
}

impl<'a> Segment<'a> {
    fn count_missing(&self) -> usize {
        self.paths.iter().zip(self.ended.iter()).zip(self.motions).map(|((path, &ended), motion)| count_missing_points(path, ended, motion)).sum()
    }

    fn find_share_end(&self, share: usize) -> usize {
        let mut work = 0;
        for (index, ((path, &ended), motion)) in self.paths.iter().zip(self.ended.iter()).zip(self.motions).enumerate() {
            work += count_missing_points(path, ended, motion);
            if work >= share {
                return index + 1;
            }
        }
        self.paths.len()
    }

    fn split_at(self, cut: usize) -> (Segment<'a>, Segment<'a>) {
        let (scales, rest_scales) = self.scales.split_at(cut);
        let (paths, rest_paths) = self.paths.split_at_mut(cut);
        let (ended, rest_ended) = self.ended.split_at_mut(cut);
        let (motions, rest_motions) = self.motions.split_at(cut);
        (Segment { scales, paths, ended, motions }, Segment { scales: rest_scales, paths: rest_paths, ended: rest_ended, motions: rest_motions })
    }

    fn split_by_work(self, share: usize) -> Vec<Segment<'a>> {
        let mut segments = Vec::new();
        let mut rest = self;
        loop {
            let cut = rest.find_share_end(share);
            if cut >= rest.paths.len() {
                segments.push(rest);
                return segments;
            }
            let (head, tail) = rest.split_at(cut);
            segments.push(head);
            rest = tail;
        }
    }

    fn extend(self, noise: &impl Noise, params: &Curl) {
        let tracks = self.paths.iter_mut().zip(self.ended.iter_mut()).zip(self.scales).zip(self.motions);
        for (((path, ended), &scale), motion) in tracks {
            if let Some(motion) = motion {
                extend(noise, params, scale, path, ended, motion.points);
            }
        }
    }
}

fn count_missing_points(path: &[Vec3], ended: bool, motion: &Option<Motion>) -> usize {
    match motion {
        Some(motion) if !ended => motion.points.saturating_sub(path.len()),
        _ => 0,
    }
}

fn ramp(x: f32, width: f32) -> f32 {
    if width <= 0.0 { 1.0 } else { smoothstep(x / width) }
}

fn slerp_identity(q: Quat, t: f32) -> Quat {
    Quat { x: q.x * t, y: q.y * t, z: q.z * t, w: lerp(1.0, q.w, t) }.normalized()
}

pub(crate) fn align_axis(axis: &str) -> Vec3 {
    match axis {
        "+x" => [1.0, 0.0, 0.0],
        "-x" => [-1.0, 0.0, 0.0],
        "-y" => [0.0, -1.0, 0.0],
        "+z" => [0.0, 0.0, 1.0],
        "-z" => [0.0, 0.0, -1.0],
        _ => [0.0, 1.0, 0.0],
    }
}

fn cache_key(p: &Curl, count: usize) -> [u32; 4] {
    [p.seed as u32, p.octaves, p.roughness.to_bits(), count as u32]
}

fn extend(noise: &impl Noise, params: &Curl, scale: f32, path: &mut Vec<Vec3>, ended: &mut bool, points: usize) {
    while !*ended && path.len() < points {
        let p = path[path.len() - 1];
        match normalize(velocity(noise, params, scale, p)) {
            Some(dir) => path.push(add(p, mul(dir, STEP))),
            None => *ended = true,
        }
    }
}

fn velocity(noise: &impl Noise, params: &Curl, scale: f32, p: Vec3) -> Vec3 {
    flow(noise, params, scale, p, 0, params.octaves)
}

fn flow(noise: &impl Noise, params: &Curl, scale: f32, p: Vec3, field: u64, octaves: u32) -> Vec3 {
    let inv = 1.0 / scale.max(1e-6);
    let q = mul(p, inv);
    let e = 1e-3;
    let offsets: [Vec3; 3] = std::array::from_fn(|c| seed_offset(params.seed, c as u64 + 3 * field));
    let potential = |c: usize, d: Vec3| fbm(noise, add(add(q, d), offsets[c]), octaves, 2.0, params.roughness);
    let partial = |c: usize, axis: usize| {
        let mut d = [0.0; 3];
        d[axis] = e;
        (potential(c, d) - potential(c, mul(d, -1.0))) / (2.0 * e)
    };
    [partial(2, 1) - partial(1, 2), partial(0, 2) - partial(2, 0), partial(1, 0) - partial(0, 1)]
}

fn sample(path: &[Vec3], distance: f32) -> (Vec3, Option<Vec3>) {
    if path.len() < 2 || distance <= 0.0 {
        let tangent = (path.len() >= 2).then(|| normalize(sub(path[1], path[0]))).flatten();
        return (path.first().copied().unwrap_or([0.0; 3]), tangent);
    }
    let f = (distance / STEP).min((path.len() - 1) as f32);
    let k = (f.floor() as usize).min(path.len() - 2);
    let t = f - k as f32;
    let (a, b) = (path[k], path[k + 1]);
    let tangent = sub(b, a);
    (add(a, mul(tangent, t)), normalize(tangent).filter(|_| length(tangent) > 0.0))
}

fn wobble_fields<'a>(cache: &'a mut Option<CurlCache>, params: &Curl, count: usize) -> &'a mut WobbleFields {
    let key = (params.seed, params.roughness.to_bits(), params.scale.to_bits(), count);
    if !matches!(cache, Some(CurlCache::Wobble(f)) if f.key == key) {
        *cache = Some(CurlCache::Wobble(WobbleFields { key, rest: vec![None; count], stations: vec![([0.0; 3], [0.0; 3]); count] }));
    }
    let Some(CurlCache::Wobble(fields)) = cache else { unreachable!("wobble fields are built above") };
    fields
}

fn wobble(ctx: &Context, params: &Curl, instances: &mut [Instance], weights: &[f32], fields: &mut WobbleFields) {
    let (drive_time, phase) = match params.drive {
        Drive::Auto => (ctx.time, 0.0),
        Drive::Manual => (0.0, params.phase),
    };
    let loop_period = if params.loop_period.abs() > 1e-6 { params.loop_period as f64 } else { 1.0 };
    let axis = align_axis(&params.align_axis);
    let gain = WOBBLE_GAIN * params.travel * params.follow * damping(params.roughness, params.octaves);
    let cached = fields.rest.iter_mut().zip(fields.stations.iter_mut());
    for ((it, &w), (rest, stations)) in instances.iter_mut().zip(weights).zip(cached) {
        if w == 0.0 {
            continue;
        }
        let laps = compute_laps(params, it.index as u64);
        let u = (phase as f64
            + drive_time * params.time_scale as f64 * laps as f64 / loop_period)
            .rem_euclid(1.0) as f32;
        let blend = 1.0 - (1.0 - 2.0 * u).abs();
        if rest.is_none_or(|r| r.map(f32::to_bits) != it.rest.map(f32::to_bits)) {
            *stations = (flow(ctx.noise, params, params.scale, it.rest, 0, 1), flow(ctx.noise, params, params.scale, it.rest, 1, 1));
            *rest = Some(it.rest);
        }
        let (a, b) = *stations;
        let v = [lerp(a[0], b[0], blend), lerp(a[1], b[1], blend), lerp(a[2], b[2], blend)];
        it.position = add(it.position, mul(v, gain * w));
        if params.align > 0.0
            && let Some(dir) = normalize(v)
        {
            it.rotation = slerp_identity(Quat::from_to(axis, dir), (params.align * w).min(1.0)).mul(it.rotation);
        }
    }
}

fn damping(roughness: f32, octaves: u32) -> f32 {
    if octaves <= 1 {
        return 1.0;
    }
    let r = roughness.clamp(0.0, 1.0);
    let k = DAMPING.iter().position(|&(x, _)| x >= r).unwrap_or(DAMPING.len() - 1).max(1);
    let ((x0, y0), (x1, y1)) = (DAMPING[k - 1], DAMPING[k]);
    let two = lerp(y0, y1, ((r - x0) / (x1 - x0)).clamp(0.0, 1.0));
    two.powf(1.0 + 0.7 * (octaves - 2) as f32)
}

fn compute_laps(params: &Curl, index: u64) -> u32 {
    let laps_span = params.laps_max.saturating_sub(params.laps_min) + 1;
    params.laps_min + ((hash01(params.seed, index, 3) * laps_span as f32) as u32).min(laps_span - 1)
}

pub(crate) struct CurlFrame {
    pub lap_time: f32,
    pub phase: f32,
    pub intro: f32,
}

pub(crate) struct MotionPaths<'a> {
    pub paths: &'a [Vec<Vec3>],
    pub is_changed: bool,
}

pub(crate) struct MotionRow {
    pub laps: u32,
    pub birth: f32,
}

pub(crate) fn compute_curl_frame(ctx: &Context, params: &Curl) -> CurlFrame {
    let (drive_time, phase) = match params.drive {
        Drive::Auto => (ctx.time, 0.0),
        Drive::Manual => (0.0, params.phase),
    };
    let loop_period = if params.loop_period.abs() > 1e-6 { params.loop_period as f64 } else { 1.0 };
    CurlFrame {
        lap_time: (drive_time * params.time_scale as f64 / loop_period).rem_euclid(1.0) as f32,
        phase,
        intro: smoothstep(ctx.time as f32 / INTRO_SECONDS),
    }
}

pub(crate) fn compute_motion_row(params: &Curl, index: u64) -> MotionRow {
    MotionRow { laps: compute_laps(params, index), birth: hash01(params.seed, index, 1) }
}

pub(crate) fn compute_path_points(params: &Curl) -> usize {
    let steps = (params.travel.abs() / STEP).ceil() as usize;
    let reach = ((params.travel * params.life).abs() / STEP).floor() as usize + 3;
    reach.min(steps + 1).max(2)
}

pub(crate) fn trace_motion_paths<'a>(
    noise: &impl Noise,
    params: &Curl,
    instances: &[Instance],
    cache: &'a mut Option<CurlCache>,
    points: usize,
) -> MotionPaths<'a> {
    let key = cache_key(params, instances.len());
    let is_rebuilt = !matches!(cache, Some(CurlCache::Paths(c)) if c.key == key);
    if is_rebuilt {
        let n = instances.len();
        let paths = instances.iter().map(|it| vec![it.rest]).collect();
        *cache = Some(CurlCache::Paths(CurlPaths { key, scales: vec![params.scale; n], paths, ended: vec![false; n], motions: Vec::new(), cursor: 0 }));
    }
    let Some(CurlCache::Paths(built)) = cache else { unreachable!("curl paths are built above") };
    let is_refreshed = built.refresh(params.scale, instances);
    let is_short = built.paths.iter().zip(&built.ended).any(|(path, &ended)| !ended && path.len() < points);
    if is_short {
        built.motions.clear();
        built.motions.resize(built.paths.len(), Some(Motion { fade: 1.0, arc: 0.0, points }));
        built.trace(noise, params);
    }
    MotionPaths { paths: &built.paths, is_changed: is_rebuilt || is_refreshed || is_short }
}
