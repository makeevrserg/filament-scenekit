use crate::pack::model::{ColorSpace, PackError, TextureReport};
use crate::pack::util::{MATERIALS_DIR, list_params, read_json};
use serde_json::Value;
use sk_core::audit::model::{GradientAxis, TextureFinding};
use sk_core::manifest::model::{Manifest, Procedural};
use std::collections::{HashMap, HashSet};
use std::path::Path;

const MAX_MOBILE_TEXTURE_DIM: u32 = 1024;
const SPHERE_WARN_SEGMENTS: u32 = 80;
const SPHERE_HIGH_SEGMENTS: u32 = 160;
const TRANSPARENT_MESH_WARN_COUNT: usize = 16;
const ASTC_6X6_MIN_PSNR: f64 = 36.0;

fn format_texture_finding(texture: &TextureReport, finding: TextureFinding) -> Option<String> {
    let idx = texture.index;
    let uri = &texture.uri;
    match finding {
        TextureFinding::SolidColor { width, height } => Some(format!(
            "warning: [optimize] texture {idx} ({uri}, {width}x{height}): solid color — replace with a uniform color parameter or 4x4 texture"
        )),
        TextureFinding::Gradient1D {
            width,
            height,
            axis,
            suggested_width,
            suggested_height,
            savings_factor,
        } => {
            let axis_name = match axis {
                GradientAxis::Vertical => "vertical",
                GradientAxis::Horizontal => "horizontal",
            };
            Some(format!(
                "warning: [optimize] texture {idx} ({uri}, {width}x{height}): 1D {axis_name} gradient — resize to {suggested_width}x{suggested_height} LUT (~{savings_factor}x smaller VRAM & bundle)"
            ))
        }
        TextureFinding::LowDetailOversized {
            width,
            height,
            unique_colors,
            suggested_width,
            suggested_height,
        } => {
            let current = u64::from(width) * u64::from(height);
            let suggested = (u64::from(suggested_width) * u64::from(suggested_height)).max(1);
            let factor = (current / suggested).max(2);
            Some(format!(
                "warning: [optimize] texture {idx} ({uri}, {width}x{height}): flat/low-detail ({unique_colors} colors) — downscale to {suggested_width}x{suggested_height} ({factor}x less VRAM)"
            ))
        }
        TextureFinding::OpaqueAlpha { width, height } => {
            if texture.color_space != ColorSpace::Srgb {
                return None;
            }
            Some(format!(
                "warning: [optimize] texture {idx} ({uri}, {width}x{height}): 100% opaque alpha channel — save as RGB without alpha"
            ))
        }
    }
}

fn collect_texture_warnings(textures: &[TextureReport], warnings: &mut Vec<String>) {
    for texture in textures {
        if texture.width > MAX_MOBILE_TEXTURE_DIM || texture.height > MAX_MOBILE_TEXTURE_DIM {
            warnings.push(format!(
                "warning: [optimize] texture {} ({}, {}x{}): exceeds {MAX_MOBILE_TEXTURE_DIM}px mobile budget — resize to <= {MAX_MOBILE_TEXTURE_DIM}x{MAX_MOBILE_TEXTURE_DIM}",
                texture.index, texture.uri, texture.width, texture.height
            ));
        }
        for &finding in &texture.findings {
            if let Some(line) = format_texture_finding(texture, finding) {
                warnings.push(line);
            }
        }
        if let Some(psnr) = texture.astc_6x6_fallback_psnr {
            warnings.push(format!(
                "warning: [optimize] texture {} ({}, {}x{}): fell back to ASTC 4x4 (6x6 PSNR {psnr:.1} dB < {ASTC_6X6_MIN_PSNR:.1} dB) — sharp detail costs 2.25x more VRAM; downscale or smooth if acceptable",
                texture.index, texture.uri, texture.width, texture.height
            ));
        }
    }
}

fn read_transparent_materials(folder: &Path) -> Result<HashSet<String>, PackError> {
    let materials_dir = folder.join(MATERIALS_DIR);
    if !materials_dir.is_dir() {
        return Ok(HashSet::new());
    }
    let mut transparent = HashSet::new();
    for path in list_params(&materials_dir)? {
        let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(material_id) = file_name.strip_suffix(".params.json") else {
            continue;
        };
        let params = read_json(&path)?;
        let blending = params
            .get("blending")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if matches!(blending, "transparent" | "fade" | "add") {
            transparent.insert(material_id.to_owned());
        }
    }
    Ok(transparent)
}

fn collect_cloner_source_uids(manifest: &Manifest) -> HashSet<&str> {
    manifest
        .generators
        .iter()
        .filter_map(|generator| generator.cloner.as_ref())
        .flat_map(|cloner| cloner.sources.iter().map(String::as_str))
        .collect()
}

fn collect_geometry_warnings(
    manifest: &Manifest,
    transparent_materials: &HashSet<String>,
    warnings: &mut Vec<String>,
) {
    let cloner_sources = collect_cloner_source_uids(manifest);
    let datablocks_by_uid: HashMap<&str, _> = manifest
        .datablocks
        .iter()
        .map(|block| (block.uid.as_str(), block))
        .collect();
    let mut reported_spheres = HashSet::new();
    let mut transparent_mesh_count = 0usize;
    for node in &manifest.nodes {
        if node.kind != "mesh" || cloner_sources.contains(node.uid.as_str()) {
            continue;
        }
        let Some(uid) = node.datablock.as_deref() else {
            continue;
        };
        let Some(block) = datablocks_by_uid.get(uid) else {
            continue;
        };
        if let Some(Procedural::Sphere(sphere)) = &block.procedural
            && sphere.segments >= SPHERE_WARN_SEGMENTS
            && reported_spheres.insert(uid)
        {
            let tris = u64::from(sphere.segments) * u64::from((sphere.segments / 2).max(2)) * 2;
            let severity = if sphere.segments >= SPHERE_HIGH_SEGMENTS {
                "HIGH: "
            } else {
                ""
            };
            warnings.push(format!(
                "warning: [optimize] {severity}mesh '{}' sphere has segments={} (~{tris} tris) — lower segments to 32-64 on mobile",
                node.name, sphere.segments
            ));
        }
        let is_transparent = node.visible
            && block.primitives.iter().any(|primitive| {
                primitive
                    .material
                    .as_deref()
                    .is_some_and(|material| transparent_materials.contains(material))
            });
        if is_transparent {
            transparent_mesh_count += 1;
        }
    }
    if transparent_mesh_count >= TRANSPARENT_MESH_WARN_COUNT {
        warnings.push(format!(
            "warning: [optimize] scene has {transparent_mesh_count} separate transparent/additive meshes — merge overlapping layers to reduce mobile TBDR overdraw"
        ));
    }
}

pub(crate) fn collect_optimization_warnings(
    folder: &Path,
    manifest: &Manifest,
    textures: &[TextureReport],
) -> Result<Vec<String>, PackError> {
    let mut warnings = Vec::new();
    collect_texture_warnings(textures, &mut warnings);
    let transparent_materials = read_transparent_materials(folder)?;
    collect_geometry_warnings(manifest, &transparent_materials, &mut warnings);
    Ok(warnings)
}
