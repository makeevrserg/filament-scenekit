use crate::lsystem::model::{CurveSettings, Drawing, Path, PathPoint, Recipe, Sample};
use crate::lsystem::util::read_drawing_route;
use crate::math::model::Vec3;
use crate::math::util::{add, compute_length, mul, sub};
use std::ops::Add as _;

fn eval_hermite(p0: Vec3, m0: Vec3, p1: Vec3, m1: Vec3, param: f32) -> Vec3 {
    let t2 = param * param;
    let t3 = t2 * param;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + param;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    add(
        add(mul(p0, h00), mul(m0, h10)),
        add(mul(p1, h01), mul(m1, h11)),
    )
}

fn eval_bspline(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, param: f32) -> Vec3 {
    let inv = 1.0 - param;
    let b0 = inv * inv * inv / 6.0;
    let b1 = (3.0 * param * param * param - 6.0 * param * param + 4.0) / 6.0;
    let b2 = (-3.0 * param * param * param + 3.0 * param * param + 3.0 * param + 1.0) / 6.0;
    let b3 = param * param * param / 6.0;
    add(add(mul(p0, b0), mul(p1, b1)), add(mul(p2, b2), mul(p3, b3)))
}

fn extrapolate_point(points: &[PathPoint], index: isize) -> Vec3 {
    let count = points.len();
    if index < 0 {
        sub(mul(points[0].position, 2.0), points[1].position)
    } else if index as usize >= count {
        sub(
            mul(points[count - 1].position, 2.0),
            points[count - 2].position,
        )
    } else {
        points[index as usize].position
    }
}

fn compute_segment_position(
    points: &[PathPoint],
    kind: &str,
    index: usize,
    tension: f32,
    param: f32,
) -> Vec3 {
    let start = &points[index];
    let end = &points[index + 1];
    match kind {
        "catmull_rom" => {
            let m0 = mul(
                sub(
                    points[index + 1].position,
                    points[index.saturating_sub(1)].position,
                ),
                tension,
            );
            let m1 = mul(
                sub(
                    points[index.add(2).min(points.len() - 1)].position,
                    points[index].position,
                ),
                tension,
            );
            eval_hermite(start.position, m0, end.position, m1, param)
        }
        "bspline" => {
            let base = index as isize;
            eval_bspline(
                extrapolate_point(points, base - 1),
                extrapolate_point(points, base),
                extrapolate_point(points, base + 1),
                extrapolate_point(points, base + 2),
                param,
            )
        }
        _ => add(
            start.position,
            mul(sub(end.position, start.position), param),
        ),
    }
}

fn compute_segment_steps(base: u32, density: f32, total: f32, start: Vec3, end: Vec3) -> u32 {
    let mut steps = base.max(1);
    if density > 0.0 && total > 0.0 {
        let share = compute_length(sub(end, start)) / total;
        let scaled = share * density / steps as f32;
        steps *= (scaled.ceil() as u32).max(1);
    }
    steps
}

pub(crate) fn sample_path(
    curve: &CurveSettings,
    drawing: &Drawing,
    path: &Path,
    density: f32,
    out: &mut Vec<Sample>,
) {
    out.clear();
    let points = &path.points;
    let count = points.len();
    let kind = if curve.subdivisions > 1 {
        curve.kind.as_str()
    } else {
        "linear"
    };
    let base = if kind == "catmull_rom" || kind == "bspline" {
        curve.subdivisions
    } else {
        1
    };
    let total: f32 = points
        .windows(2)
        .map(|window| compute_length(sub(window[1].position, window[0].position)))
        .sum();
    let tension = (1.0 - curve.tension) as f32;
    for index in 0..count - 1 {
        let start = &points[index];
        let end = &points[index + 1];
        let steps = compute_segment_steps(base, density, total, start.position, end.position);
        for sub_index in 0..steps {
            let param = sub_index as f32 / steps as f32;
            let position = compute_segment_position(points, kind, index, tension, param);
            let up = add(mul(start.up, 1.0 - param), mul(end.up, param));
            let owner = if sub_index == 0 { start } else { end };
            out.push(Sample {
                position,
                up,
                width: start.width + (end.width - start.width) * param,
                distance: start.distance + (end.distance - start.distance) * param,
                v: 0.0,
                route: read_drawing_route(drawing, owner.node, owner.stage),
            });
        }
    }
    let last = &points[count - 1];
    out.push(Sample {
        position: last.position,
        up: last.up,
        width: last.width,
        distance: last.distance,
        v: 0.0,
        route: read_drawing_route(drawing, last.node, last.stage),
    });
    let mut run = 0.0;
    for index in 1..out.len() {
        run += compute_length(sub(out[index].position, out[index - 1].position));
        out[index].v = run;
    }
    if run > 0.0 {
        out.iter_mut().for_each(|sample| sample.v /= run);
    }
}

pub(crate) fn apply_pen_v(path: &Path, samples: &mut [Sample]) {
    let start = path.points[0].distance - path.root;
    if start <= 0.0 {
        return;
    }
    let length = path.points[path.points.len() - 1].distance - path.points[0].distance;
    let reach = start + length;
    if reach > 0.0 {
        samples
            .iter_mut()
            .for_each(|sample| sample.v = (start + sample.v * length) / reach);
    }
}

fn interpolate_sample_at(samples: &[Sample], target_v: f32) -> Sample {
    let index = samples
        .windows(2)
        .position(|window| target_v <= window[1].v)
        .unwrap_or(samples.len() - 2);
    let start = samples[index];
    let end = samples[index + 1];
    let span = end.v - start.v;
    let weight = if span > 0.0 {
        (target_v - start.v) / span
    } else {
        0.0
    };
    Sample {
        position: add(
            start.position,
            mul(sub(end.position, start.position), weight),
        ),
        up: add(mul(start.up, 1.0 - weight), mul(end.up, weight)),
        width: start.width + (end.width - start.width) * weight,
        distance: start.distance + (end.distance - start.distance) * weight,
        v: target_v,
        route: if weight > 0.0 { end.route } else { start.route },
    }
}

pub(crate) fn trim_samples(recipe: &Recipe, samples: &mut Vec<Sample>) {
    let render = &recipe.render;
    let low = ((render.start + render.offset) as f32).clamp(0.0, 1.0);
    let high = ((render.end + render.offset) as f32).clamp(0.0, 1.0);
    if low <= 0.0 && high >= 1.0 {
        return;
    }
    if high <= low {
        samples.clear();
        return;
    }
    let mut kept = vec![interpolate_sample_at(samples, low)];
    kept.extend(
        samples
            .iter()
            .copied()
            .filter(|sample| sample.v > low + 1e-6 && sample.v < high - 1e-6),
    );
    kept.push(interpolate_sample_at(samples, high));
    for sample in &mut kept {
        sample.v = (sample.v - low) / (high - low);
    }
    *samples = kept;
}
