use crate::astc::model::AstcBlockSize;
use crate::pack::model::{ColorSpace, TextureReport};
use crate::pack::util::collect_optimization_warnings;
use sk_core::audit::model::{GradientAxis, TextureFinding};
use sk_core::manifest::model::{
    Datablock, Manifest, Node, Primitive, Procedural, ProceduralSphere,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static AUDIT_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn build_temp_dir(tag: &str) -> PathBuf {
    let seq = AUDIT_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "sk-pack-audit-test-{tag}-{}-{seq}",
        std::process::id()
    ))
}

fn build_texture_report(
    index: usize,
    uri: &str,
    width: u32,
    height: u32,
    findings: Vec<TextureFinding>,
    astc_6x6_fallback_psnr: Option<f64>,
) -> TextureReport {
    TextureReport {
        index,
        uri: uri.to_owned(),
        width,
        height,
        color_space: ColorSpace::Srgb,
        block_size: if astc_6x6_fallback_psnr.is_some() {
            AstcBlockSize::B4x4
        } else {
            AstcBlockSize::B6x6
        },
        rgba8_bytes: (width * height * 4) as usize,
        astc_bytes: (width * height) as usize,
        rgb_psnr: 42.0,
        alpha_psnr: None,
        findings,
        astc_6x6_fallback_psnr,
    }
}

fn build_sample_manifest() -> Manifest {
    let datablocks = vec![
        Datablock {
            uid: "sphere_block".to_owned(),
            name: "Sphere 2".to_owned(),
            procedural: Some(Procedural::Sphere(ProceduralSphere {
                radius: 1.0,
                segments: 239,
                topology: "standard".to_owned(),
            })),
            provenance: None,
            primitives: vec![Primitive {
                material: Some("mat_glow".to_owned()),
                ..Primitive::default()
            }],
        },
        Datablock {
            uid: "plane_block".to_owned(),
            name: "GlowPlane".to_owned(),
            procedural: None,
            provenance: None,
            primitives: vec![Primitive {
                material: Some("mat_glow".to_owned()),
                ..Primitive::default()
            }],
        },
    ];
    let mut nodes = vec![Node {
        uid: "n_sphere".to_owned(),
        kind: "mesh".to_owned(),
        name: "Sphere 2".to_owned(),
        visible: true,
        datablock: Some("sphere_block".to_owned()),
        ..Node::default()
    }];
    for i in 0..17 {
        nodes.push(Node {
            uid: format!("n_plane_{i}"),
            kind: "mesh".to_owned(),
            name: format!("Plane {i}"),
            visible: true,
            datablock: Some("plane_block".to_owned()),
            ..Node::default()
        });
    }
    Manifest {
        nodes,
        datablocks,
        ..Manifest::default()
    }
}

fn build_sample_textures() -> Vec<TextureReport> {
    vec![
        build_texture_report(
            3,
            "assets/images/map_gradient.png",
            500,
            500,
            vec![TextureFinding::Gradient1D {
                width: 500,
                height: 500,
                axis: GradientAxis::Vertical,
                suggested_width: 4,
                suggested_height: 256,
                savings_factor: 244,
            }],
            None,
        ),
        build_texture_report(
            4,
            "assets/images/flipper_albedo.png",
            1024,
            1024,
            vec![
                TextureFinding::OpaqueAlpha {
                    width: 1024,
                    height: 1024,
                },
                TextureFinding::LowDetailOversized {
                    width: 1024,
                    height: 1024,
                    unique_colors: 47,
                    suggested_width: 512,
                    suggested_height: 512,
                },
            ],
            Some(34.5),
        ),
    ]
}

#[test]
fn given_texture_and_geometry_issues_when_audited_then_emits_actionable_optimize_warnings() {
    let dir = build_temp_dir("all");
    let materials = dir.join("materials");
    assert!(std::fs::create_dir_all(&materials).is_ok());
    assert!(
        std::fs::write(
            materials.join("mat_glow.params.json"),
            r#"{ "blending": "add" }"#
        )
        .is_ok()
    );
    let manifest = build_sample_manifest();
    let textures = build_sample_textures();

    let result = collect_optimization_warnings(&dir, &manifest, &textures);
    assert!(std::fs::remove_dir_all(&dir).is_ok());

    assert!(result.is_ok());
    let Ok(warnings) = result else {
        return;
    };
    let joined = warnings.join("\n");
    assert!(joined.contains("1D vertical gradient — resize to 4x256 LUT (~244x smaller"));
    assert!(joined.contains("flat/low-detail (47 colors) — downscale to 512x512"));
    assert!(joined.contains("100% opaque alpha channel"));
    assert!(joined.contains("fell back to ASTC 4x4 (6x6 PSNR 34.5 dB < 36.0 dB)"));
    assert!(joined.contains("HIGH: mesh 'Sphere 2' sphere has segments=239"));
    assert!(joined.contains("scene has 18 separate transparent/additive meshes"));
}
