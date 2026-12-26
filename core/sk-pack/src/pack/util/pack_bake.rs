use crate::astc::model::{AstcBlockSize, AstcError, AstcTexture};
use crate::ktx2::util::encode_rgba8;
use crate::mesh::model::SliceReader;
use crate::mesh::util::bake_mesh;
use crate::pack::model::{
    BakeTools, ColorSpace, PackError, PreparedImage, TextureReport, UsedImages,
};
use crate::pack::util::{
    ASTC_DIR, MESHES_DIR, PACKED_DIR, TEXTURES_DIR, WORK_DIR, set_json_field, write_bytes,
};
use crate::pixel::util::decode_image;
use serde_json::{Value, json};
use sk_core::audit::util::analyze_rgba8_texture;
use sk_core::manifest::model::Manifest;
use sk_core::process::model::ToolRunError;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::Ordering;

const ASTC_6X6_MIN_PSNR: f64 = 36.0;

fn is_psnr_acceptable(astc: &AstcTexture) -> bool {
    astc.rgb_psnr >= ASTC_6X6_MIN_PSNR
        && astc.alpha_psnr.is_none_or(|psnr| psnr >= ASTC_6X6_MIN_PSNR)
}

fn load_group_images(
    folder: &Path,
    manifest: &Manifest,
    used: &UsedImages,
    group: &[usize],
    tools: BakeTools<'_>,
) -> Result<Vec<PreparedImage>, PackError> {
    let mut loaded = Vec::with_capacity(group.len());
    for &index in group {
        if tools.cancel.load(Ordering::Relaxed) {
            return Err(PackError::Cancelled);
        }
        let Some(&color_space) = used.color_spaces.get(&index) else {
            continue;
        };
        let Some(image) = manifest.images.get(index) else {
            continue;
        };
        let Some(uri) = image.uri.as_deref().filter(|uri| !uri.is_empty()) else {
            continue;
        };
        let path = folder.join(uri);
        let bytes = std::fs::read(&path).map_err(|error| PackError::Io {
            path: path.clone(),
            source: Box::new(error),
        })?;
        let pixels = decode_image(&bytes).map_err(|source| PackError::Pixel {
            path: path.clone(),
            source,
        })?;
        let rgba8 = encode_rgba8(&pixels);
        loaded.push(PreparedImage {
            index,
            uri: uri.to_string(),
            path,
            color_space,
            pixels,
            rgba8,
        });
    }
    Ok(loaded)
}

fn encode_single_astc(
    image: &PreparedImage,
    block_size: AstcBlockSize,
    staging: &Path,
    tools: BakeTools<'_>,
) -> Result<AstcTexture, PackError> {
    if tools.cancel.load(Ordering::Relaxed) {
        return Err(PackError::Cancelled);
    }
    let work_dir = staging
        .join(WORK_DIR)
        .join(format!("{}_{}", image.index, block_size.label()));
    let is_srgb = image.color_space == ColorSpace::Srgb;
    let encoded = tools.basisu.encode(
        &image.pixels,
        is_srgb,
        block_size,
        &work_dir,
        tools.runner,
        tools.cancel,
    );
    match encoded {
        Ok(astc) => Ok(astc),
        Err(AstcError::Tool(ToolRunError::Cancelled)) => Err(PackError::Cancelled),
        Err(source) => Err(PackError::Astc {
            path: image.path.clone(),
            source,
        }),
    }
}

fn try_encode_group_6x6(
    images: &[PreparedImage],
    staging: &Path,
    tools: BakeTools<'_>,
    fallback_psnr: &mut BTreeMap<usize, f64>,
) -> Result<Option<Vec<AstcTexture>>, PackError> {
    let mut encoded = Vec::with_capacity(images.len());
    for image in images {
        let astc = encode_single_astc(image, AstcBlockSize::B6x6, staging, tools)?;
        if !is_psnr_acceptable(&astc) {
            let lowest = astc
                .alpha_psnr
                .map_or(astc.rgb_psnr, |alpha| astc.rgb_psnr.min(alpha));
            fallback_psnr.insert(image.index, lowest);
            return Ok(None);
        }
        encoded.push(astc);
    }
    Ok(Some(encoded))
}

fn encode_group_astc(
    images: &[PreparedImage],
    staging: &Path,
    tools: BakeTools<'_>,
) -> Result<Vec<AstcTexture>, PackError> {
    let mut fallback_psnr = BTreeMap::new();
    if let Some(encoded_6x6) = try_encode_group_6x6(images, staging, tools, &mut fallback_psnr)? {
        return Ok(encoded_6x6);
    }
    let mut fallback = Vec::with_capacity(images.len());
    for image in images {
        let mut astc = encode_single_astc(image, AstcBlockSize::B4x4, staging, tools)?;
        astc.fallback_6x6_psnr = fallback_psnr.get(&image.index).copied();
        fallback.push(astc);
    }
    Ok(fallback)
}

pub(crate) fn bake_textures(
    folder: &Path,
    staging: &Path,
    manifest: &Manifest,
    used: &UsedImages,
    tools: BakeTools<'_>,
    tree: &mut Value,
) -> Result<Vec<TextureReport>, PackError> {
    let mut reports = Vec::new();
    for group in &used.groups {
        let images = load_group_images(folder, manifest, used, group, tools)?;
        if images.is_empty() {
            continue;
        }
        let encoded = encode_group_astc(&images, staging, tools)?;
        for (image, astc) in images.into_iter().zip(encoded) {
            let index = image.index;
            write_bytes(
                &staging.join(TEXTURES_DIR).join(format!("{index}.ktx2")),
                &image.rgba8,
            )?;
            write_bytes(
                &staging.join(ASTC_DIR).join(format!("{index}.ktx2")),
                &astc.bytes,
            )?;
            let baked_uri = json!(format!("{PACKED_DIR}/{TEXTURES_DIR}/{index}.ktx2"));
            let astc_uri = json!(format!("{PACKED_DIR}/{ASTC_DIR}/{index}.ktx2"));
            set_json_field(tree, &["images"], index, "baked", baked_uri)?;
            set_json_field(tree, &["images"], index, "bakedAstc", astc_uri)?;
            let findings = analyze_rgba8_texture(
                image.pixels.width,
                image.pixels.height,
                &image.pixels.pixels,
                image.pixels.has_source_alpha,
            );
            reports.push(TextureReport {
                index,
                uri: image.uri,
                width: image.pixels.width,
                height: image.pixels.height,
                color_space: image.color_space,
                block_size: astc.block_size,
                rgba8_bytes: image.rgba8.len(),
                astc_bytes: astc.bytes.len(),
                rgb_psnr: astc.rgb_psnr,
                alpha_psnr: astc.alpha_psnr,
                findings,
                astc_6x6_fallback_psnr: astc.fallback_6x6_psnr,
            });
        }
    }
    reports.sort_by_key(|report| report.index);
    Ok(reports)
}

const STRIPPED_BAKED_PRIMITIVE_FIELDS: [&str; 9] = [
    "attributes",
    "indices",
    "morphTargets",
    "skinWeights",
    "positions",
    "normals",
    "uvs",
    "colors",
    "tangents",
];

fn strip_baked_primitive_fields(block_value: &mut Value, primitive_index: usize) {
    let Some(primitive_object) = block_value
        .get_mut("primitives")
        .and_then(|items| items.get_mut(primitive_index))
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    for field in STRIPPED_BAKED_PRIMITIVE_FIELDS {
        primitive_object.remove(field);
    }
}

pub(crate) fn bake_meshes(
    folder: &Path,
    staging: &Path,
    manifest: &Manifest,
    tree: &mut Value,
) -> Result<usize, PackError> {
    let mut reader = SliceReader::new(folder);
    let mut baked = 0;
    for (block_index, block) in manifest.datablocks.iter().enumerate() {
        let block_value = tree
            .get_mut("datablocks")
            .and_then(|blocks| blocks.get_mut(block_index))
            .ok_or(PackError::MissingDatablock { index: block_index })?;
        if let Some(object) = block_value.as_object_mut() {
            object.remove("provenance");
        }
        if block.procedural.is_some() {
            continue;
        }
        for (primitive_index, primitive) in block.primitives.iter().enumerate() {
            let Some(blob) = bake_mesh(primitive, &mut reader)? else {
                continue;
            };
            let name = format!("{}_{primitive_index}.skmesh", block.uid);
            write_bytes(&staging.join(MESHES_DIR).join(&name), &blob)?;
            let uri = format!("{PACKED_DIR}/{MESHES_DIR}/{name}");
            let reference = json!({
                "uri": uri,
                "byteOffset": 0,
                "byteLength": blob.len(),
            });
            set_json_field(
                block_value,
                &["primitives"],
                primitive_index,
                "baked",
                reference,
            )?;
            strip_baked_primitive_fields(block_value, primitive_index);
            baked += 1;
        }
    }
    Ok(baked)
}
