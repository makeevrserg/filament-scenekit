use crate::model::NumberRange;
use std::ops::Mul;

pub fn compute_number_range(
    minimum: f64,
    maximum: f64,
    binding_id: &str,
    initial: f64,
) -> NumberRange {
    let has_range = maximum > minimum;
    let mut slider_min = if has_range { minimum } else { 0.0_f64.min(initial) };
    let mut slider_max = if has_range {
        maximum
    } else {
        1.0_f64.max(initial.abs().mul(2.0).max(10.0))
    };
    if !has_range && binding_id.contains("elapsed") {
        slider_min = 0.0;
        slider_max = 1.0;
    }
    let span = slider_max - slider_min;
    let step = if span <= 2.0 {
        0.005
    } else if span <= 20.0 {
        0.05
    } else {
        0.1
    };
    NumberRange {
        has_range,
        slider_min,
        slider_max,
        step,
        spin_min: if has_range { minimum } else { -1_000_000.0 },
        spin_max: if has_range { maximum } else { 1_000_000.0 },
    }
}
