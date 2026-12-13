use crate::manifest::model::{Curve, CurvePoint};
use std::ops::Add as _;

fn evaluate_bezier(control: [[f32; 2]; 4], param: f32) -> [f32; 2] {
    let inv = 1.0 - param;
    let b0 = inv * inv * inv;
    let b1 = 3.0 * inv * inv * param;
    let b2 = 3.0 * inv * param * param;
    let b3 = param * param * param;
    std::array::from_fn(|axis| {
        b0 * control[0][axis]
            + b1 * control[1][axis]
            + b2 * control[2][axis]
            + b3 * control[3][axis]
    })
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
    let out_tangent = start.tangent_out.unwrap_or_else(|| {
        let slope = compute_auto_slope(points, index);
        [span / 3.0, slope * span / 3.0]
    });
    let in_tangent = end.tangent_in.unwrap_or_else(|| {
        let slope = compute_auto_slope(points, index + 1);
        [-span / 3.0, -slope * span / 3.0]
    });
    let control = [
        [start.x, start.y],
        [start.x + out_tangent[0], start.y + out_tangent[1]],
        [end.x + in_tangent[0], end.y + in_tangent[1]],
        [end.x, end.y],
    ];
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    for _ in 0..40 {
        let mid = 0.5 * (low + high);
        if evaluate_bezier(control, mid)[0] < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    evaluate_bezier(control, 0.5 * (low + high))[1]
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
