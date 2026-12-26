use crate::manifest::model::{Curve, CurvePoint};
use std::ops::Add as _;

fn solve_cubic_x(handle_x1: f32, handle_x2: f32, target_x: f32) -> f32 {
    if target_x <= 0.0 {
        return 0.0;
    }
    if target_x >= 1.0 {
        return 1.0;
    }
    let coeff_a = 3.0 * handle_x1 - 3.0 * handle_x2 + 1.0;
    let coeff_b = 3.0 * handle_x2 - 6.0 * handle_x1;
    let coeff_c = 3.0 * handle_x1;
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    let mut param = target_x;
    for _ in 0..40 {
        let value = ((coeff_a * param + coeff_b) * param + coeff_c) * param;
        let error = value - target_x;
        if error == 0.0 {
            return param;
        }
        if error < 0.0 {
            low = param;
        } else {
            high = param;
        }
        if high - low <= 1e-6 {
            return 0.5 * (low + high);
        }
        let slope = (3.0 * coeff_a * param + 2.0 * coeff_b) * param + coeff_c;
        if slope.abs() > 1e-6 {
            let step = error / slope;
            let next = param - step;
            if step.abs() <= 1e-6 && next >= low && next <= high {
                return next;
            }
            if next > low && next < high {
                param = next;
                continue;
            }
        }
        param = 0.5 * (low + high);
    }
    0.5 * (low + high)
}

fn compute_auto_slope(points: &[CurvePoint], index: usize) -> f32 {
    let prev = &points[index.saturating_sub(1)];
    let next = &points[index.add(1).min(points.len() - 1)];
    let dx = next.x - prev.x;
    if dx > 0.0 {
        (next.y - prev.y) / dx
    } else {
        0.0
    }
}

fn evaluate_segment(points: &[CurvePoint], index: usize, x: f32) -> f32 {
    let start = &points[index];
    let end = &points[index + 1];
    let span = end.x - start.x;
    if span <= 0.0 {
        return end.y;
    }
    match start.interpolation.as_str() {
        "linear" => return start.y + (end.y - start.y) * (x - start.x) / span,
        "constant" | "step" => return start.y,
        _ => {}
    }
    let is_uniform_handles = start.tangent_out.is_none() && end.tangent_in.is_none();
    let out_tangent = start.tangent_out.unwrap_or_else(|| {
        let slope = compute_auto_slope(points, index);
        [span / 3.0, slope * span / 3.0]
    });
    let in_tangent = end.tangent_in.unwrap_or_else(|| {
        let slope = compute_auto_slope(points, index + 1);
        [-span / 3.0, -slope * span / 3.0]
    });
    let normalized_x = (x - start.x) / span;
    let param = if is_uniform_handles {
        normalized_x.clamp(0.0, 1.0)
    } else {
        solve_cubic_x(out_tangent[0] / span, 1.0 + in_tangent[0] / span, normalized_x)
    };
    let inv = 1.0 - param;
    let y0 = start.y;
    let y1 = start.y + out_tangent[1];
    let y2 = end.y + in_tangent[1];
    let y3 = end.y;
    inv * inv * inv * y0
        + 3.0 * inv * inv * param * y1
        + 3.0 * inv * param * param * y2
        + param * param * param * y3
}

pub(crate) fn evaluate_curve(curve: &Curve, x: f32) -> f32 {
    let points = &curve.points;
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return x;
    };
    if x <= first.x {
        return first.y;
    }
    if x >= last.x {
        return last.y;
    }
    let index = points
        .windows(2)
        .position(|window| x <= window[1].x)
        .unwrap_or(points.len() - 2);
    evaluate_segment(points, index, x)
}
