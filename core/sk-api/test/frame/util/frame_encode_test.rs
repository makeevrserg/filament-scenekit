use crate::frame::util::{NODE_ROW_BYTES, store_rows, update_module_basis};

fn build_transform_bytes(matrices: &[[f32; 16]]) -> Vec<u8> {
    let mut out = vec![0u8; matrices.len() * NODE_ROW_BYTES];
    let _ = store_rows(&mut out, matrices.iter().copied());
    out
}

fn build_translation_matrix(tx: f32, ty: f32, tz: f32) -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, tx, ty, tz, 1.0,
    ]
}

#[test]
fn given_module_transforms_when_only_translation_changes_then_reports_positions_only() {
    let mut basis = Vec::new();
    let frame_0 = build_transform_bytes(&[
        build_translation_matrix(1.0, 2.0, 3.0),
        build_translation_matrix(-4.0, 5.0, 6.0),
    ]);
    assert!(!update_module_basis(&mut basis, &frame_0));

    let frame_1 = build_transform_bytes(&[
        build_translation_matrix(10.0, 20.0, 30.0),
        build_translation_matrix(-40.0, 50.0, 60.0),
    ]);
    assert!(update_module_basis(&mut basis, &frame_1));
}

#[test]
fn given_captured_basis_when_rotation_or_scale_changes_then_reports_full_upload_and_recaptures() {
    let mut basis = Vec::new();
    let frame_0 = build_transform_bytes(&[build_translation_matrix(0.0, 0.0, 0.0)]);
    assert!(!update_module_basis(&mut basis, &frame_0));

    let mut scaled = build_translation_matrix(1.0, 2.0, 3.0);
    scaled[0] = 2.0;
    let frame_1 = build_transform_bytes(&[scaled]);
    assert!(!update_module_basis(&mut basis, &frame_1));

    let mut moved_scaled = scaled;
    moved_scaled[12] = 9.0;
    let frame_2 = build_transform_bytes(&[moved_scaled]);
    assert!(update_module_basis(&mut basis, &frame_2));
}

#[test]
fn given_captured_basis_when_clone_count_changes_then_reports_full_upload_and_rebuilds() {
    let mut basis = Vec::new();
    let frame_0 = build_transform_bytes(&[build_translation_matrix(1.0, 0.0, 0.0)]);
    assert!(!update_module_basis(&mut basis, &frame_0));

    let frame_1 = build_transform_bytes(&[
        build_translation_matrix(1.0, 0.0, 0.0),
        build_translation_matrix(2.0, 0.0, 0.0),
    ]);
    assert!(!update_module_basis(&mut basis, &frame_1));

    let frame_2 = build_transform_bytes(&[
        build_translation_matrix(5.0, 0.0, 0.0),
        build_translation_matrix(6.0, 0.0, 0.0),
    ]);
    assert!(update_module_basis(&mut basis, &frame_2));
}
