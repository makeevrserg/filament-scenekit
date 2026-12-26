use crate::manifest::model::{Keyframe, Tangent};
use crate::timeline::util::find_timeline_curve;
use crate::value::model::Value;
use serde_json::json;
use std::time::Duration;

struct HandlePair {
    out_dt: f32,
    in_dt: f32,
}

struct SplineRef {
    p0: f64,
    p3: f64,
    out_dx: f64,
    out_dy: f64,
    in_dx: f64,
    in_dy: f64,
    span: f64,
}

fn evaluate_cubic_x(spline: &SplineRef, param: f64) -> f64 {
    let inv = 1.0 - param;
    let h1 = spline.out_dx / spline.span;
    let h2 = 1.0 + spline.in_dx / spline.span;
    3.0 * inv * inv * param * h1 + 3.0 * inv * param * param * h2 + param * param * param
}

fn evaluate_cubic_y(spline: &SplineRef, param: f64) -> f64 {
    let inv = 1.0 - param;
    let p1 = spline.p0 + spline.out_dy;
    let p2 = spline.p3 + spline.in_dy;
    inv * inv * inv * spline.p0
        + 3.0 * inv * inv * param * p1
        + 3.0 * inv * param * param * p2
        + param * param * param * spline.p3
}

fn build_custom_pair_keyframes(pair: &HandlePair) -> Vec<Keyframe> {
    vec![
        Keyframe {
            time: 0.0,
            value: json!({ "kind": "number", "value": 0.0 }),
            interpolation: Some("spline".to_string()),
            tangent_mode: Some("custom".to_string()),
            tangent_in: None,
            tangent_out: Some(Tangent {
                dt: pair.out_dt,
                dv: json!(0.8),
            }),
            broken: false,
        },
        Keyframe {
            time: 1.0,
            value: json!({ "kind": "number", "value": 1.0 }),
            interpolation: Some("spline".to_string()),
            tangent_mode: Some("custom".to_string()),
            tangent_in: Some(Tangent {
                dt: pair.in_dt,
                dv: json!(-0.2),
            }),
            tangent_out: None,
            broken: false,
        },
    ]
}

#[test]
fn given_auto_tangent_spline_when_sampled_then_matches_exact_cubic() {
    let keyframes = vec![
        Keyframe {
            time: 0.0,
            value: json!({ "kind": "number", "value": 1.0 }),
            interpolation: Some("spline".to_string()),
            tangent_mode: None,
            tangent_in: None,
            tangent_out: None,
            broken: false,
        },
        Keyframe {
            time: 2.0,
            value: json!({ "kind": "number", "value": 5.0 }),
            interpolation: Some("spline".to_string()),
            tangent_mode: None,
            tangent_in: None,
            tangent_out: None,
            broken: false,
        },
        Keyframe {
            time: 4.0,
            value: json!({ "kind": "number", "value": 2.0 }),
            interpolation: Some("spline".to_string()),
            tangent_mode: None,
            tangent_in: None,
            tangent_out: None,
            broken: false,
        },
    ];
    let curve = find_timeline_curve(&keyframes);
    assert!(curve.is_some());
    let Some(curve) = curve else {
        return;
    };
    let auto_slope_mid = (2.0 - 1.0) / 4.0;
    let reference = SplineRef {
        p0: 1.0,
        p3: 5.0,
        out_dx: 2.0 / 3.0,
        out_dy: 0.0,
        in_dx: -2.0 / 3.0,
        in_dy: auto_slope_mid * (-2.0 / 3.0),
        span: 2.0,
    };
    for step in 0..=40 {
        let param = step as f64 / 40.0;
        let secs = 2.0 * evaluate_cubic_x(&reference, param);
        let sampled = curve.sample(Duration::from_secs_f64(secs));
        let expected = evaluate_cubic_y(&reference, param);
        let Value::Number(actual) = sampled else {
            assert_eq!(sampled, Value::Number(expected));
            return;
        };
        assert!((actual - expected).abs() < 1e-11);
    }
}

#[test]
fn given_custom_and_extreme_tangent_splines_when_sampled_then_inverts_cubic_x_accurately() {
    let handle_pairs = [
        HandlePair {
            out_dt: 0.1,
            in_dt: -0.1,
        },
        HandlePair {
            out_dt: 0.0,
            in_dt: 0.0,
        },
        HandlePair {
            out_dt: 1.0,
            in_dt: -1.0,
        },
        HandlePair {
            out_dt: 0.85,
            in_dt: -0.15,
        },
    ];
    for pair in handle_pairs {
        let keyframes = build_custom_pair_keyframes(&pair);
        let curve = find_timeline_curve(&keyframes);
        assert!(curve.is_some());
        let Some(curve) = curve else {
            return;
        };
        let reference = SplineRef {
            p0: 0.0,
            p3: 1.0,
            out_dx: f64::from(pair.out_dt),
            out_dy: 0.8,
            in_dx: f64::from(pair.in_dt),
            in_dy: -0.2,
            span: 1.0,
        };
        for step in 0..=40 {
            let param = step as f64 / 40.0;
            let time = evaluate_cubic_x(&reference, param);
            let sampled = curve.sample(Duration::from_secs_f64(time));
            let expected = evaluate_cubic_y(&reference, param);
            let Value::Number(actual) = sampled else {
                assert_eq!(sampled, Value::Number(expected));
                return;
            };
            assert!(
                (actual - expected).abs() < 1e-7,
                "pair=({}, {}) param={param} time={time} actual={actual} expected={expected}",
                pair.out_dt,
                pair.in_dt,
            );
        }
    }
}
