use godot::builtin::Variant;

pub fn read_float_argument(arguments: &[&Variant]) -> f64 {
    arguments
        .first()
        .and_then(|value| value.try_to_relaxed::<f64>().ok())
        .unwrap_or(0.0)
}

pub fn read_int_argument(arguments: &[&Variant]) -> i64 {
    arguments
        .first()
        .and_then(|value| value.try_to_relaxed::<i64>().ok())
        .unwrap_or(-1)
}

pub fn read_bool_argument(arguments: &[&Variant]) -> bool {
    arguments.first().is_some_and(|value| value.booleanize())
}
