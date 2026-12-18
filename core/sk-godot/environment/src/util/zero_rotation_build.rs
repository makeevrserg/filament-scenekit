use godot::builtin::VarArray;
use godot::meta::ToGodot;

pub(crate) fn build_zero_rotation() -> VarArray {
    let mut zero = VarArray::new();
    for _ in 0..3 {
        zero.push(&0_i64.to_variant());
    }
    zero
}
