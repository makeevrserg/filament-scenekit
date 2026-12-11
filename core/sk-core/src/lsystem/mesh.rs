use super::recipe::{CurveSettings, Pen, Recipe};
use super::turtle::{Drawing, Path};
use crate::math::{Quat, Vec3, add, cross, length, mul, normalize, sub};

#[derive(Debug, Clone, Default)]
pub struct Geometry {
    pub lines: bool,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub flow: Vec<f32>,
    pub indices: Vec<u32>,
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Default)]
pub struct Group {
    pub material: Option<String>,
    pub start: u32,
    pub count: u32,
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    position: Vec3,
    up: Vec3,
    width: f32,
    distance: f32,
    v: f32,
    route: [f32; 2],
}

#[derive(Clone, Default)]
pub(crate) struct Scratch {
    samples: Vec<Sample>,
    axes: Vec<Vec3>,
    frames: Vec<(Vec3, Vec3)>,
    face_normals: Vec<Vec3>,
}

impl Geometry {
    fn clear(&mut self) {
        self.positions.clear();
        self.normals.clear();
        self.uvs.clear();
        self.flow.clear();
        self.indices.clear();
        self.groups.clear();
    }

    fn vertex(&mut self, p: Vec3, n: Vec3, uv: [f32; 2], s: &Sample) -> u32 {
        let i = (self.positions.len() / 3) as u32;
        self.positions.extend(p);
        self.normals.extend(n);
        self.uvs.extend(uv);
        self.flow.extend([s.distance, s.route[0], s.route[1], 0.0]);
        i
    }
}

pub(crate) fn build(recipe: &Recipe, drawing: &Drawing, scratch: &mut Scratch, out: &mut Geometry) {
    out.clear();
    let mode = recipe.render.mode.as_str();
    out.lines = mode == "lines";
    if mode == "none" {
        return;
    }
    let trunk_start = out.indices.len() as u32;
    let reach = drawing
        .paths
        .iter()
        .filter(|p| p.pen.is_none())
        .filter_map(|p| p.points.last())
        .map(|p| p.distance)
        .fold(0.0f32, f32::max);
    for path in drawing.paths.iter().filter(|p| p.pen.is_none() && p.points.len() >= 2) {
        sample(&recipe.curve, drawing, path, 0.0, &mut scratch.samples);
        trim(recipe, &mut scratch.samples);
        if scratch.samples.len() < 2 {
            continue;
        }
        if out.lines {
            lines(&scratch.samples, out);
        } else {
            tube(recipe, reach, scratch, out);
        }
    }
    out.groups.push(Group { material: recipe.render.material.clone(), start: trunk_start, count: out.indices.len() as u32 - trunk_start });
    for (symbol, pen) in &recipe.pens {
        let Some(c) = symbol.chars().next() else { continue };
        let start = out.indices.len() as u32;
        for path in drawing.paths.iter().filter(|p| p.pen == Some(c) && p.points.len() >= 2) {
            let ruffle = &pen.section.ruffle;
            let density = if ruffle.amplitude != 0.0 && ruffle.waves > 0.0 { 8.0 * ruffle.waves as f32 } else { 0.0 };
            sample(&recipe.curve, drawing, path, density, &mut scratch.samples);
            pen_v(path, &mut scratch.samples);
            if out.lines {
                lines(&scratch.samples, out);
            } else {
                ribbon(recipe, pen, scratch, out);
            }
        }
        out.groups.push(Group { material: pen.material.clone(), start, count: out.indices.len() as u32 - start });
    }
}

fn sample(curve: &CurveSettings, drawing: &Drawing, path: &Path, density: f32, out: &mut Vec<Sample>) {
    out.clear();
    let points = &path.points;
    let n = points.len();
    let p = |i: isize| -> Vec3 {
        if i < 0 {
            sub(mul(points[0].position, 2.0), points[1].position)
        } else if i as usize >= n {
            sub(mul(points[n - 1].position, 2.0), points[n - 2].position)
        } else {
            points[i as usize].position
        }
    };
    let kind = if curve.subdivisions > 1 { curve.kind.as_str() } else { "linear" };
    let base = if kind == "catmull_rom" || kind == "bspline" { curve.subdivisions } else { 1 };
    let total: f32 = points.windows(2).map(|w| length(sub(w[1].position, w[0].position))).sum();
    let tension = (1.0 - curve.tension) as f32;
    for i in 0..n - 1 {
        let (a, b) = (&points[i], &points[i + 1]);
        let mut steps = base.max(1);
        if density > 0.0 && total > 0.0 {
            let share = length(sub(b.position, a.position)) / total;
            steps *= ((share * density / steps as f32).ceil() as u32).max(1);
        }
        for j in 0..steps {
            let u = j as f32 / steps as f32;
            let position = match kind {
                "catmull_rom" => {
                    let m0 = mul(sub(points[i + 1].position, points[i.saturating_sub(1)].position), tension);
                    let m1 = mul(sub(points[(i + 2).min(n - 1)].position, points[i].position), tension);
                    hermite(a.position, m0, b.position, m1, u)
                }
                "bspline" => {
                    let i = i as isize;
                    bspline(p(i - 1), p(i), p(i + 1), p(i + 2), u)
                }
                _ => add(a.position, mul(sub(b.position, a.position), u)),
            };
            let up = add(mul(a.up, 1.0 - u), mul(b.up, u));
            let owner = if j == 0 { a } else { b };
            out.push(Sample {
                position,
                up,
                width: a.width + (b.width - a.width) * u,
                distance: a.distance + (b.distance - a.distance) * u,
                v: 0.0,
                route: drawing.route(owner.node, owner.stage),
            });
        }
    }
    let last = &points[n - 1];
    out.push(Sample {
        position: last.position,
        up: last.up,
        width: last.width,
        distance: last.distance,
        v: 0.0,
        route: drawing.route(last.node, last.stage),
    });
    let mut run = 0.0;
    for k in 1..out.len() {
        run += length(sub(out[k].position, out[k - 1].position));
        out[k].v = run;
    }
    if run > 0.0 {
        out.iter_mut().for_each(|s| s.v /= run);
    }
}

fn pen_v(path: &Path, samples: &mut [Sample]) {
    let start = path.points[0].distance - path.root;
    if start <= 0.0 {
        return;
    }
    let length = path.points[path.points.len() - 1].distance - path.points[0].distance;
    let reach = start + length;
    if reach > 0.0 {
        samples.iter_mut().for_each(|s| s.v = (start + s.v * length) / reach);
    }
}

fn trim(recipe: &Recipe, samples: &mut Vec<Sample>) {
    let r = &recipe.render;
    let lo = ((r.start + r.offset) as f32).clamp(0.0, 1.0);
    let hi = ((r.end + r.offset) as f32).clamp(0.0, 1.0);
    if lo <= 0.0 && hi >= 1.0 {
        return;
    }
    if hi <= lo {
        samples.clear();
        return;
    }
    let at = |samples: &[Sample], v: f32| -> Sample {
        let k = samples.windows(2).position(|w| v <= w[1].v).unwrap_or(samples.len() - 2);
        let (a, b) = (samples[k], samples[k + 1]);
        let span = b.v - a.v;
        let t = if span > 0.0 { (v - a.v) / span } else { 0.0 };
        Sample {
            position: add(a.position, mul(sub(b.position, a.position), t)),
            up: add(mul(a.up, 1.0 - t), mul(b.up, t)),
            width: a.width + (b.width - a.width) * t,
            distance: a.distance + (b.distance - a.distance) * t,
            v,
            route: if t > 0.0 { b.route } else { a.route },
        }
    };
    let mut kept = vec![at(samples, lo)];
    kept.extend(samples.iter().copied().filter(|s| s.v > lo + 1e-6 && s.v < hi - 1e-6));
    kept.push(at(samples, hi));
    for s in &mut kept {
        s.v = (s.v - lo) / (hi - lo);
    }
    *samples = kept;
}

fn hermite(p0: Vec3, m0: Vec3, p1: Vec3, m1: Vec3, t: f32) -> Vec3 {
    let (t2, t3) = (t * t, t * t * t);
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    add(add(mul(p0, h00), mul(m0, h10)), add(mul(p1, h01), mul(m1, h11)))
}

fn bspline(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, u: f32) -> Vec3 {
    let v = 1.0 - u;
    let b0 = v * v * v / 6.0;
    let b1 = (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0;
    let b2 = (-3.0 * u * u * u + 3.0 * u * u + 3.0 * u + 1.0) / 6.0;
    let b3 = u * u * u / 6.0;
    add(add(mul(p0, b0), mul(p1, b1)), add(mul(p2, b2), mul(p3, b3)))
}

fn lines(samples: &[Sample], out: &mut Geometry) {
    let base = (out.positions.len() / 3) as u32;
    for s in samples {
        out.positions.extend(s.position);
        out.flow.extend([s.distance, s.route[0], s.route[1], 0.0]);
    }
    for k in 0..samples.len() as u32 - 1 {
        out.indices.extend([base + k, base + k + 1]);
    }
}

fn transport(samples: &[Sample], axes: &mut Vec<Vec3>, frames: &mut Vec<(Vec3, Vec3)>) {
    axes.clear();
    frames.clear();
    let n = samples.len();
    for k in 0..n {
        let d = if k + 1 < n { sub(samples[k + 1].position, samples[k].position) } else { sub(samples[k].position, samples[k - 1].position) };
        axes.push(normalize(d).unwrap_or([0.0; 3]));
    }
    let first = axes[0];
    let mut up = if first[1].abs() > 0.9 {
        normalize(cross([1.0, 0.0, 0.0], first)).unwrap_or([0.0; 3])
    } else {
        normalize(cross([0.0, 1.0, 0.0], first)).unwrap_or([0.0; 3])
    };
    frames.push((cross(up, first), up));
    for k in 1..n {
        let (a, b) = (axes[k - 1], axes[k]);
        if a != [0.0; 3] && b != [0.0; 3] {
            up = Quat::from_to(a, b).rotate(up);
        }
        frames.push((cross(up, b), up));
    }
}

fn turtle_frames(samples: &[Sample], axes: &mut Vec<Vec3>, frames: &mut Vec<(Vec3, Vec3)>) {
    axes.clear();
    frames.clear();
    let n = samples.len();
    let mut previous = [0.0, 1.0, 0.0];
    for k in 0..n {
        let d = if k + 1 < n { sub(samples[k + 1].position, samples[k].position) } else { sub(samples[k].position, samples[k - 1].position) };
        let axis = normalize(d).unwrap_or(previous);
        previous = axis;
        axes.push(axis);
        let left = normalize(cross(samples[k].up, axis)).unwrap_or([0.0; 3]);
        let up = normalize(cross(axis, left)).unwrap_or(samples[k].up);
        frames.push((left, up));
    }
}

fn taper(curve: Option<&crate::manifest::Curve>, v: f32) -> f32 {
    curve.filter(|c| !c.points.is_empty()).map_or(1.0, |c| crate::curve::evaluate(c, v))
}

fn tube(recipe: &Recipe, reach: f32, scratch: &mut Scratch, out: &mut Geometry) {
    let samples = &scratch.samples;
    transport(samples, &mut scratch.axes, &mut scratch.frames);
    let radial = recipe.render.radial.max(3);
    let scale = recipe.values.scale as f32 * 0.5;
    let base = (out.positions.len() / 3) as u32;
    let taper_curve = recipe.render.taper.as_ref();
    let (sines, cosines): (Vec<f32>, Vec<f32>) =
        (0..radial).map(|k| (k as f32 / radial as f32 * std::f32::consts::TAU).sin_cos()).unzip();
    let mut radii = Vec::with_capacity(samples.len());
    for (k, s) in samples.iter().enumerate() {
        let (left, up) = scratch.frames[k];
        let t = if reach > 0.0 { s.distance / reach } else { 0.0 };
        let r = s.width * scale * taper(taper_curve, t);
        radii.push(r);
        for j in 0..radial as usize {
            let dir = add(mul(up, -cosines[j]), mul(left, sines[j]));
            out.vertex(add(s.position, mul(dir, r)), dir, [j as f32 / radial as f32, s.v], s);
        }
    }
    for i in 0..samples.len() as u32 - 1 {
        for j in 0..radial {
            let a = base + i * radial + j;
            let a1 = base + i * radial + (j + 1) % radial;
            let b = a + radial;
            let b1 = a1 + radial;
            out.indices.extend([a, b1, b, a, a1, b1]);
        }
    }
    if recipe.render.cap_ends {
        let last = samples.len() - 1;
        for (k, end) in [(0usize, false), (last, true)] {
            let (left, up) = scratch.frames[k];
            let axis = scratch.axes[k];
            let normal = if end { axis } else { mul(axis, -1.0) };
            let center = out.vertex(samples[k].position, normal, [0.5, 0.5], &samples[k]);
            for j in 0..radial as usize {
                let dir = add(mul(up, -cosines[j]), mul(left, sines[j]));
                out.vertex(add(samples[k].position, mul(dir, radii[k])), normal, [0.5 + 0.5 * cosines[j], 0.5 + 0.5 * sines[j]], &samples[k]);
            }
            for j in 0..radial {
                let a = center + 1 + j;
                let b = center + 1 + (j + 1) % radial;
                if end {
                    out.indices.extend([center, a, b]);
                } else {
                    out.indices.extend([center, b, a]);
                }
            }
        }
    }
}

fn ribbon(recipe: &Recipe, pen: &Pen, scratch: &mut Scratch, out: &mut Geometry) {
    let samples = &scratch.samples;
    turtle_frames(samples, &mut scratch.axes, &mut scratch.frames);
    let columns = pen.section.columns.clamp(3, 15) as usize;
    let fold = (pen.section.fold as f32).to_radians();
    let (fold_sin, fold_cos) = fold.sin_cos();
    let ruffle = &pen.section.ruffle;
    let base = (out.positions.len() / 3) as u32;
    let rows = samples.len();
    let stride = 2 * columns;
    let grid = &mut scratch.face_normals;
    grid.clear();
    for (k, s) in samples.iter().enumerate() {
        let (across, lift_axis) = scratch.frames[k];
        let half = 0.5 * pen.width as f32 * recipe.values.scale as f32 * s.width * taper(pen.taper.as_ref(), s.v);
        let cycle = std::f32::consts::TAU * ruffle.waves as f32 * s.v;
        let waves = [(cycle + (ruffle.phase as f32).to_radians()).sin(), cycle.sin()];
        for j in 0..columns {
            let u = j as f32 / (columns - 1) as f32;
            let signed = (1.0 - 2.0 * u) * half;
            let wave = if signed > 0.0 { waves[0] } else { waves[1] };
            let lift = if half > 0.0 { ruffle.amplitude as f32 * half * (signed / half).powi(2) * wave } else { 0.0 };
            let along = signed * fold_cos - lift * fold_sin * signed.signum();
            let normal = signed.abs() * fold_sin + lift * fold_cos;
            grid.push(add(s.position, add(mul(across, along), mul(lift_axis, normal))));
        }
    }
    for r in 0..rows {
        let v = samples[r].v;
        let (_, fallback) = scratch.frames[r];
        for side in 0..2 {
            for j in 0..columns {
                let at = |rr: usize, jj: usize| grid[rr * columns + jj];
                let ds = sub(at(r, (j + 1).min(columns - 1)), at(r, j.saturating_sub(1)));
                let dt = sub(at((r + 1).min(rows - 1), j), at(r.saturating_sub(1), j));
                let normal = normalize(cross(ds, dt)).unwrap_or(fallback);
                let normal = if side == 0 { normal } else { mul(normal, -1.0) };
                out.vertex(grid[r * columns + j], normal, [j as f32 / (columns - 1) as f32, v], &samples[r]);
            }
        }
    }
    for r in 0..rows - 1 {
        let row = base + (r * stride) as u32;
        let next = row + stride as u32;
        for j in 0..columns as u32 - 1 {
            let (a, b) = (row + j, next + j);
            out.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
        for j in 0..columns as u32 - 1 {
            let (a, b) = (row + columns as u32 + j, next + columns as u32 + j);
            out.indices.extend([a, b + 1, a + 1, a, b, b + 1]);
        }
    }
}
