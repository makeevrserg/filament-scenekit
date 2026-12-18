use godot::builtin::{Basis, Transform3D, Vector3};

pub(crate) fn has_matrix(worlds: &[f32], index: usize) -> bool {
    (index + 1) * 16 <= worlds.len()
}

pub(crate) fn compute_transform(worlds: &[f32], index: usize) -> Transform3D {
    let offset = index * 16;
    let column = |start: usize| Vector3::new(worlds[start], worlds[start + 1], worlds[start + 2]);
    let basis = Basis::from_cols(
        column(offset),
        column(offset + 4),
        column(offset + 8),
    );
    Transform3D::new(basis, column(offset + 12))
}
