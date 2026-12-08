use crate::manifest::{Curl, Drive};
use crate::math::{Quat, Vec3, add, length, lerp, mul, normalize, smoothstep, sub};
use crate::noise::{Noise, fbm, hash01, seed_offset};
use crate::scene::{Context, Instance};

const STEP: f32 = 0.05;
const INTRO_SECONDS: f32 = 0.3;
const LIFE_CYCLE_MAX_CLONES: usize = 20000;
const WOBBLE_GAIN: f32 = 0.15;
const DAMPING: [(f32, f32); 8] =
    [(0.0, 1.0), (0.1, 0.922), (0.2, 0.784), (0.3, 0.678), (0.4, 0.609), (0.6, 0.535), (0.8, 0.5), (1.0, 0.481)];
const SCALE_TOLERANCE: f32 = 0.005;
const REFRESH_BUDGET: usize = 48;

pub(crate) enum CurlCache {
    Paths(CurlPaths),
    Wobble(WobbleFields),
}

pub(crate) struct CurlPaths {
    key: [u32; 4],
    scales: Vec<f32>,
    paths: Vec<Vec<Vec3>>,
    ended: Vec<bool>,
    cursor: usize,
}

pub(crate) struct WobbleFields {
    key: (u64, u32, u32, usize),
    rest: Vec<Option<Vec3>>,
    stations: Vec<(Vec3, Vec3)>,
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
        *cache = Some(CurlCache::Paths(CurlPaths { key, scales: vec![params.scale; n], paths, ended: vec![false; n], cursor: 0 }));
    }
    let Some(CurlCache::Paths(built)) = cache else { unreachable!("curl paths are built above") };
    built.refresh(params.scale, instances);
    let intro = smoothstep(ctx.time as f32 / INTRO_SECONDS);
    let (drive_time, phase) = match params.drive {
        Drive::Auto => (ctx.time, 0.0),
        Drive::Manual => (0.0, params.phase),
    };
    let laps_span = params.laps_max.saturating_sub(params.laps_min) + 1;
    let loop_period = if params.loop_period.abs() > 1e-6 { params.loop_period as f64 } else { 1.0 };
    let axis = align_axis(&params.align_axis);
    let cached = built.paths.iter_mut().zip(built.ended.iter_mut()).zip(built.scales.iter());
    for ((it, &w), ((path, ended), &traced_scale)) in instances.iter_mut().zip(weights).zip(cached) {
        if w == 0.0 {
            continue;
        }
        let i = it.index as u64;
        let laps = params.laps_min + ((hash01(params.seed, i, 3) * laps_span as f32) as u32).min(laps_span - 1);
        let u = ((phase + params.birth_spread * hash01(params.seed, i, 1)) as f64
            + drive_time * params.time_scale as f64 * laps as f64 / loop_period)
            .rem_euclid(1.0) as f32;
        let looping = params.mode == "loop";
        let (fade, arc) = if looping {
            (1.0, params.travel * params.life * (1.0 - (std::f32::consts::TAU * u).cos()) / 4.0)
        } else if params.life > 0.0 && u < params.life {
            let age = u / params.life;
            (ramp(age, params.fade_in) * ramp(1.0 - age, params.fade_out), params.travel * u)
        } else {
            (0.0, 0.0)
        };
        it.scale = mul(it.scale, lerp(1.0, fade, w) * intro);
        if intro <= 0.0 || fade <= 0.0 {
            continue;
        }
        let needed = if arc > 0.0 { (arc / STEP).floor() as usize + 2 } else { 2 };
        extend(ctx.noise, params, traced_scale, path, ended, needed.min(steps + 1));
        let (point, tangent) = sample(&path[..path.len().min(steps + 1)], arc);
        it.position = add(it.position, mul(sub(point, it.rest), params.follow * w));
        if params.align > 0.0
            && let Some(dir) = tangent
        {
            it.rotation = slerp_identity(Quat::from_to(axis, dir), (params.align * w).min(1.0)).mul(it.rotation);
        }
    }
}

impl CurlPaths {
    fn refresh(&mut self, scale: f32, instances: &[Instance]) {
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
    }
}

fn ramp(x: f32, width: f32) -> f32 {
    if width <= 0.0 { 1.0 } else { smoothstep(x / width) }
}

fn slerp_identity(q: Quat, t: f32) -> Quat {
    Quat { x: q.x * t, y: q.y * t, z: q.z * t, w: lerp(1.0, q.w, t) }.normalized()
}

fn align_axis(axis: &str) -> Vec3 {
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

fn extend(noise: &dyn Noise, params: &Curl, scale: f32, path: &mut Vec<Vec3>, ended: &mut bool, points: usize) {
    while !*ended && path.len() < points {
        let p = path[path.len() - 1];
        match normalize(velocity(noise, params, scale, p)) {
            Some(dir) => path.push(add(p, mul(dir, STEP))),
            None => *ended = true,
        }
    }
}

fn velocity(noise: &dyn Noise, params: &Curl, scale: f32, p: Vec3) -> Vec3 {
    flow(noise, params, scale, p, 0, params.octaves)
}

fn flow(noise: &dyn Noise, params: &Curl, scale: f32, p: Vec3, field: u64, octaves: u32) -> Vec3 {
    let inv = 1.0 / scale.max(1e-6);
    let q = mul(p, inv);
    let e = 1e-3;
    let potential = |c: u64, d: Vec3| {
        let o = seed_offset(params.seed, c + 3 * field);
        fbm(noise, add(add(q, d), o), octaves, 2.0, params.roughness)
    };
    let partial = |c: u64, axis: usize| {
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
    let laps_span = params.laps_max.saturating_sub(params.laps_min) + 1;
    let loop_period = if params.loop_period.abs() > 1e-6 { params.loop_period as f64 } else { 1.0 };
    let axis = align_axis(&params.align_axis);
    let gain = WOBBLE_GAIN * params.travel * params.follow * damping(params.roughness, params.octaves);
    let cached = fields.rest.iter_mut().zip(fields.stations.iter_mut());
    for ((it, &w), (rest, stations)) in instances.iter_mut().zip(weights).zip(cached) {
        if w == 0.0 {
            continue;
        }
        let i = it.index as u64;
        let laps = params.laps_min + ((hash01(params.seed, i, 3) * laps_span as f32) as u32).min(laps_span - 1);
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
