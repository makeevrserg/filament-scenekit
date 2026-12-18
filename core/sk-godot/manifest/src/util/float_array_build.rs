use godot::builtin::VarArray;
use godot::meta::ToGodot;

pub(crate) fn build_floats(items: &[f32]) -> VarArray {
    let mut array = VarArray::new();
    for item in items {
        array.push(&f64::from(*item).to_variant());
    }
    array
}
