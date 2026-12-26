use crate::memory::TextureCache;
use crate::model::{ImagePixels, PixelLayout, SceneSource, SourceCopy, SourceFile, SourceImage};
use godot::builtin::{PackedByteArray, Rid, VarArray, VarDictionary};
use godot::classes::image::{AlphaMode, Format};
use godot::classes::{
    CompressedTexture2D, Image, Json, ProjectSettings, RenderingServer, Texture2D,
};
use godot::obj::{Gd, NewGd, Singleton};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

fn find_layout(image: &Gd<Image>) -> Option<PixelLayout> {
    match image.get_format() {
        Format::L8 => Some(PixelLayout::Gray),
        Format::LA8 => Some(PixelLayout::GrayAlpha),
        Format::RGB8 => Some(PixelLayout::Rgb),
        Format::RGBA8 => Some(PixelLayout::Rgba),
        _ => None,
    }
}

fn read_pixels(texture: &Gd<Texture2D>) -> Option<ImagePixels> {
    let mut image = Image::new_gd();
    image.copy_from(&texture.get_image()?);
    image.clear_mipmaps();
    if image.is_compressed() {
        image.decompress();
    }
    let layout = find_layout(&image).unwrap_or_else(|| {
        if image.detect_alpha() == AlphaMode::NONE {
            image.convert(Format::RGB8);
            PixelLayout::Rgb
        } else {
            image.convert(Format::RGBA8);
            PixelLayout::Rgba
        }
    });
    Some(ImagePixels {
        width: image.get_width().unsigned_abs(),
        height: image.get_height().unsigned_abs(),
        layout,
        bytes: image.get_data().to_vec(),
    })
}

fn find_imported_storage(texture: &Gd<Texture2D>) -> Option<Rid> {
    let imported = texture.clone().try_cast::<CompressedTexture2D>().ok()?;
    let storage = RenderingServer::singleton().texture_get_rd_texture(imported.get_rid());
    storage.is_valid().then_some(storage)
}

fn read_images(
    entries: &VarArray,
    textures: &VarArray,
    cache: &mut TextureCache,
) -> Result<Vec<SourceImage>, ScriptValueError> {
    let mut used = HashSet::new();
    let mut images = Vec::new();
    for (entry, texture) in entries.iter_shared().zip(textures.iter_shared()) {
        let name = entry.to_script_dictionary()?.read_entry("uri")?;
        let texture = texture
            .try_to::<Gd<Texture2D>>()
            .map_err(|_| ScriptValueError::Convert {
                expected: "Texture2D",
                found: texture.get_type(),
            })?;
        let storage = find_imported_storage(&texture);
        let cached = storage.and_then(|storage| cache.find(storage));
        let Some(pixels) = cached.or_else(|| read_pixels(&texture).map(Arc::new)) else {
            continue;
        };
        if let Some(storage) = storage {
            cache.save(storage, Arc::clone(&pixels));
            used.insert(storage);
        }
        images.push(SourceImage {
            name: name.stringify().to_string(),
            pixels,
        });
    }
    cache.remove_unused(&used);
    Ok(images)
}

pub(crate) fn read_scene_source(
    built: &VarDictionary,
    textures: &mut TextureCache,
) -> Result<SceneSource, ScriptValueError> {
    let manifest_value = built.read_entry("manifest")?;
    let manifest = manifest_value.to_script_dictionary()?;
    let images = read_images(
        &manifest.read_entry("images")?.to_script_array()?,
        &built.read_entry("images")?.to_script_array()?,
        textures,
    )?;
    let mut files = Vec::new();
    for (name, content) in built.read_entry("files")?.to_script_dictionary()?.iter_shared() {
        let bytes = content
            .try_to::<PackedByteArray>()
            .map_err(|_| ScriptValueError::Convert {
                expected: "PackedByteArray",
                found: content.get_type(),
            })?;
        files.push(SourceFile {
            name: name.stringify().to_string(),
            content: bytes.to_vec(),
        });
    }
    let settings = ProjectSettings::singleton();
    let copies = built
        .read_entry("copies")?
        .to_script_dictionary()?
        .iter_shared()
        .map(|(name, origin)| SourceCopy {
            name: name.stringify().to_string(),
            origin: PathBuf::from(settings.globalize_path(&origin.stringify()).to_string()),
        })
        .collect();
    Ok(SceneSource {
        manifest: Json::stringify(&manifest_value).to_string(),
        images,
        files,
        copies,
    })
}
