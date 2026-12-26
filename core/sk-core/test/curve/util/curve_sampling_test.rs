use crate::curve::util::evaluate_curve;
use crate::manifest::model::{Curve, CurvePoint};

fn reference_bezier(control: [[f32; 2]; 4], param: f32) -> [f32; 2] {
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

fn reference_segment(start: &CurvePoint, end: &CurvePoint, x: f32) -> f32 {
    let span = end.x - start.x;
    let out_tangent = start.tangent_out.unwrap_or([span / 3.0, 0.0]);
    let in_tangent = end.tangent_in.unwrap_or([-span / 3.0, 0.0]);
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
        if reference_bezier(control, mid)[0] < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    reference_bezier(control, 0.5 * (low + high))[1]
}

#[test]
fn given_custom_bezier_contour_when_evaluated_then_matches_reference_bisection() {
    let start = CurvePoint {
        x: 0.0,
        y: -0.9116,
        interpolation: "bezier".to_string(),
        tangent_in: None,
        tangent_out: Some([0.0554, 0.8112]),
    };
    let end = CurvePoint {
        x: 0.1858,
        y: 0.9201,
        interpolation: "bezier".to_string(),
        tangent_in: Some([-0.166_666_67, 0.0]),
        tangent_out: None,
    };
    let curve = Curve {
        points: vec![start.clone(), end.clone()],
    };
    for step in 0..=100 {
        let x = 0.1858 * (step as f32) / 100.0;
        let actual = evaluate_curve(&curve, x);
        let expected = reference_segment(&start, &end, x);
        assert!((actual - expected).abs() < 1e-4);
    }
}
