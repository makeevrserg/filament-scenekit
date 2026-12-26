use crate::pack::model::{ColorSpace, PackError};
use crate::pack::util::collect_used_images;
use sk_core::manifest::model::{Manifest, Texture};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn build_temp_scene_dir(tag: &str) -> PathBuf {
    let seq = DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "sk-pack-params-test-{tag}-{}-{seq}",
        std::process::id()
    ))
}

fn build_manifest_with_textures(count: usize) -> Manifest {
    Manifest {
        textures: (0..count)
            .map(|index| Texture {
                source: Some(index),
            })
            .collect(),
        ..Manifest::default()
    }
}

#[test]
fn given_overlapping_and_disjoint_sampler_arrays_when_collected_then_merges_connected_components() {
    let dir = build_temp_scene_dir("groups");
    let materials = dir.join("materials");
    assert!(std::fs::create_dir_all(&materials).is_ok());
    let mat_a = r#"{
        "samplers": [
            { "name": "s0", "srgb": true, "textures": [0, 2] },
            { "name": "s1", "srgb": false, "textures": [3, 4] },
            { "name": "s2", "srgb": true, "textures": [1] }
        ]
    }"#;
    let mat_b = r#"{
        "samplers": [
            { "name": "s3", "srgb": true, "textures": [2, 5] },
            { "name": "s4", "srgb": false, "textures": [6] }
        ]
    }"#;
    assert!(std::fs::write(materials.join("a.params.json"), mat_a).is_ok());
    assert!(std::fs::write(materials.join("b.params.json"), mat_b).is_ok());

    let manifest = build_manifest_with_textures(7);
    let collected = collect_used_images(&dir, &manifest);
    assert!(std::fs::remove_dir_all(&dir).is_ok());

    assert!(collected.is_ok());
    let Ok(used) = collected else {
        return;
    };
    assert_eq!(
        used.groups,
        vec![vec![0, 2, 5], vec![1], vec![3, 4], vec![6]]
    );
    let expected_spaces = BTreeMap::from([
        (0, ColorSpace::Srgb),
        (1, ColorSpace::Srgb),
        (2, ColorSpace::Srgb),
        (3, ColorSpace::Linear),
        (4, ColorSpace::Linear),
        (5, ColorSpace::Srgb),
        (6, ColorSpace::Linear),
    ]);
    assert_eq!(used.color_spaces, expected_spaces);
}

#[test]
fn given_image_used_as_both_srgb_and_linear_when_collected_then_returns_conflict_error() {
    let dir = build_temp_scene_dir("conflict");
    let materials = dir.join("materials");
    assert!(std::fs::create_dir_all(&materials).is_ok());
    let params = r#"{
        "samplers": [
            { "name": "color", "srgb": true, "textures": [0] },
            { "name": "roughness", "srgb": false, "textures": [0] }
        ]
    }"#;
    assert!(std::fs::write(materials.join("m.params.json"), params).is_ok());

    let manifest = build_manifest_with_textures(1);
    let collected = collect_used_images(&dir, &manifest);
    assert!(std::fs::remove_dir_all(&dir).is_ok());

    assert!(matches!(
        collected,
        Err(PackError::ConflictingColorSpace { image: 0 })
    ));
}
