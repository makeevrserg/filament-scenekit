use crate::manifest::{Curve, CurvePoint};

pub fn evaluate(curve: &Curve, x: f32) -> f32 {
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
    let k = points.windows(2).position(|w| x <= w[1].x).unwrap_or(points.len() - 2);
    segment(points, k, x)
}

fn segment(points: &[CurvePoint], k: usize, x: f32) -> f32 {
    let (a, b) = (&points[k], &points[k + 1]);
    let span = b.x - a.x;
    if span <= 0.0 {
        return b.y;
    }
    match a.interpolation.as_str() {
        "linear" => return a.y + (b.y - a.y) * (x - a.x) / span,
        "constant" | "step" => return a.y,
        _ => {}
    }
    let out = a.tangent_out.unwrap_or_else(|| {
        let slope = auto_slope(points, k);
        [span / 3.0, slope * span / 3.0]
    });
    let inn = b.tangent_in.unwrap_or_else(|| {
        let slope = auto_slope(points, k + 1);
        [-span / 3.0, -slope * span / 3.0]
    });
    let p = [[a.x, a.y], [a.x + out[0], a.y + out[1]], [b.x + inn[0], b.y + inn[1]], [b.x, b.y]];
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if bezier(p, mid)[0] < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bezier(p, 0.5 * (lo + hi))[1]
}

fn auto_slope(points: &[CurvePoint], i: usize) -> f32 {
    let prev = &points[i.saturating_sub(1)];
    let next = &points[(i + 1).min(points.len() - 1)];
    let dx = next.x - prev.x;
    if dx > 0.0 { (next.y - prev.y) / dx } else { 0.0 }
}

fn bezier(p: [[f32; 2]; 4], t: f32) -> [f32; 2] {
    let u = 1.0 - t;
    let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    std::array::from_fn(|i| b0 * p[0][i] + b1 * p[1][i] + b2 * p[2][i] + b3 * p[3][i])
}
