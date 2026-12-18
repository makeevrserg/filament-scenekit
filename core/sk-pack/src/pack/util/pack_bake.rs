use crate::astc::model::AstcError;
use crate::ktx2::util::encode_rgba8;
use crate::mesh::model::SliceReader;
use crate::mesh::util::bake_mesh;
use crate::pack::model::{BakeTools, ColorSpace, PackError, TextureReport};
use crate::pack::util::{
    ASTC_DIR, MESHES_DIR, PACKED_DIR, TEXTURES_DIR, WORK_DIR, set_json_field, write_bytes,
};
use crate::pixel::util::decode_image;
use serde_json::{Value, json};
use sk_core::manifest::model::Manifest;
use sk_core::process::model::ToolRunError;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::Ordering;

pub(crate) fn bake_textures(
    folder: &Path,
    staging: &Path,
    manifest: &Manifest,
    used: &BTreeMap<usize, ColorSpace>,
    tools: BakeTools<'_>,
    tree: &mut Value,
) -> Result<Vec<TextureReport>, PackError> {
    let mut reports = Vec::new();
    for (index, image) in manifest.images.iter().enumerate() {
        if tools.cancel.load(Ordering::Relaxed) {
            return Err(PackError::Cancelled);
        }
        let Some(&color_space) = used.get(&index) else {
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
        let work_dir = staging.join(WORK_DIR).join(index.to_string());
        let is_srgb = color_space == ColorSpace::Srgb;
        let encoded = tools
            .basisu
            .encode(&pixels, is_srgb, &work_dir, tools.runner, tools.cancel);
        let astc = match encoded {
            Ok(astc) => astc,
            Err(AstcError::Tool(ToolRunError::Cancelled)) => return Err(PackError::Cancelled),
            Err(source) => return Err(PackError::Astc { path, source }),
        };
        write_bytes(
            &staging.join(TEXTURES_DIR).join(format!("{index}.ktx2")),
            &rgba8,
        )?;
        write_bytes(
            &staging.join(ASTC_DIR).join(format!("{index}.ktx2")),
            &astc.bytes,
        )?;
        let baked_uri = json!(format!("{PACKED_DIR}/{TEXTURES_DIR}/{index}.ktx2"));
        let astc_uri = json!(format!("{PACKED_DIR}/{ASTC_DIR}/{index}.ktx2"));
        set_json_field(tree, &["images"], index, "baked", baked_uri)?;
        set_json_field(tree, &["images"], index, "bakedAstc", astc_uri)?;
        reports.push(TextureReport {
            index,
            width: pixels.width,
            height: pixels.height,
            color_space,
            rgba8_bytes: rgba8.len(),
            astc_bytes: astc.bytes.len(),
            rgb_psnr: astc.rgb_psnr,
            alpha_psnr: astc.alpha_psnr,
        });
    }
    Ok(reports)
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
            let primitives = tree
                .get_mut("datablocks")
                .and_then(|blocks| blocks.get_mut(block_index))
                .ok_or(PackError::MissingDatablock { index: block_index })?;
            set_json_field(
                primitives,
                &["primitives"],
                primitive_index,
                "baked",
                reference,
            )?;
            baked += 1;
        }
    }
    Ok(baked)
}
