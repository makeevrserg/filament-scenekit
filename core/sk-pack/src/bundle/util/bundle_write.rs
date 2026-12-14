use crate::bundle::model::{BundleOptions, BundleProfile, BundleReport, StagedFile, StreamGroup};
use crate::pack::model::PackError;
use crate::pack::util::{
    ASTC_DIR, MANIFEST_FILE, MATERIALS_DIR, MESHES_DIR, PACKED_DIR, TEXTURES_DIR, create_dir,
    write_bytes,
};
use sk_core::bundle::model::{BundleCompression, BundleEntry, BundleError, EncodedStream};
use sk_core::bundle::util::{MAX_STREAM_BYTES, encode_bundle, parse_bundle_index};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const ASSETS_DIR: &str = "assets";
const IBL_DIR: &str = "ibl";
const DATABLOCKS_DIR: &str = "datablocks";
const MOBILE_MATERIALS_DIR: &str = "materials-mobile";
const DESKTOP_MATERIALS_DIR: &str = "materials-desktop";
const FILAMAT_SUFFIX: &str = ".filamat";
const PARAMS_SUFFIX: &str = ".params.json";
const SKMESH_SUFFIX: &str = ".skmesh";
const KTX2_SUFFIX: &str = ".ktx2";

fn build_io_error(path: &Path, error: std::io::Error) -> PackError {
    PackError::Io {
        path: path.to_path_buf(),
        source: Box::new(error),
    }
}

fn collect_files_recursive(
    root: &Path,
    archive_prefix: &str,
    suffix: Option<&str>,
    out: &mut Vec<StagedFile>,
) -> Result<(), PackError> {
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(build_io_error(root, error)),
    };
    let mut children = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| build_io_error(root, error))?.path();
        children.push(path);
    }
    children.sort();
    for child in children {
        let name = child.file_name().and_then(OsStr::to_str).ok_or_else(|| {
            PackError::MissingFileName {
                path: child.clone(),
            }
        })?;
        let archive_path = format!("{archive_prefix}/{name}");
        let metadata = std::fs::metadata(&child).map_err(|error| build_io_error(&child, error))?;
        if metadata.is_dir() {
            collect_files_recursive(&child, &archive_path, suffix, out)?;
        } else if metadata.is_file() {
            let matches_suffix = suffix.is_none_or(|expected| name.ends_with(expected));
            if matches_suffix {
                out.push(StagedFile {
                    archive_path,
                    disk_path: child,
                });
            }
        }
    }
    Ok(())
}

fn collect_core_group(folder: &Path) -> Result<StreamGroup, PackError> {
    let mut files = Vec::new();
    let packed_manifest = folder.join(PACKED_DIR).join(MANIFEST_FILE);
    if packed_manifest.is_file() {
        files.push(StagedFile {
            archive_path: format!("{PACKED_DIR}/{MANIFEST_FILE}"),
            disk_path: packed_manifest,
        });
        collect_files_recursive(
            &folder.join(PACKED_DIR).join(MATERIALS_DIR),
            &format!("{PACKED_DIR}/{MATERIALS_DIR}"),
            Some(PARAMS_SUFFIX),
            &mut files,
        )?;
        collect_files_recursive(
            &folder.join(PACKED_DIR).join(MESHES_DIR),
            &format!("{PACKED_DIR}/{MESHES_DIR}"),
            Some(SKMESH_SUFFIX),
            &mut files,
        )?;
    } else {
        let source_manifest = folder.join(MANIFEST_FILE);
        if source_manifest.is_file() {
            files.push(StagedFile {
                archive_path: MANIFEST_FILE.to_string(),
                disk_path: source_manifest,
            });
        }
        collect_files_recursive(
            &folder.join(MATERIALS_DIR),
            MATERIALS_DIR,
            Some(PARAMS_SUFFIX),
            &mut files,
        )?;
        collect_files_recursive(
            &folder.join(ASSETS_DIR).join(DATABLOCKS_DIR),
            &format!("{ASSETS_DIR}/{DATABLOCKS_DIR}"),
            None,
            &mut files,
        )?;
    }
    collect_files_recursive(
        &folder.join(ASSETS_DIR).join(IBL_DIR),
        &format!("{ASSETS_DIR}/{IBL_DIR}"),
        None,
        &mut files,
    )?;
    Ok(StreamGroup { files })
}

fn collect_materials_group(
    dir: &Path,
    archive_prefix: &str,
    required: bool,
) -> Result<StreamGroup, PackError> {
    if required && !dir.is_dir() {
        return Err(PackError::MissingMaterialsDir {
            path: dir.to_path_buf(),
        });
    }
    let mut files = Vec::new();
    collect_files_recursive(dir, archive_prefix, Some(FILAMAT_SUFFIX), &mut files)?;
    Ok(StreamGroup { files })
}

fn resolve_mobile_materials_dir(folder: &Path, options: &BundleOptions) -> PathBuf {
    if let Some(custom) = &options.mobile_materials {
        return custom.clone();
    }
    let dedicated = folder.join(MOBILE_MATERIALS_DIR);
    if dedicated.is_dir() {
        return dedicated;
    }
    folder.join(MATERIALS_DIR)
}

fn resolve_desktop_materials_dir(folder: &Path, options: &BundleOptions) -> PathBuf {
    if let Some(custom) = &options.desktop_materials {
        return custom.clone();
    }
    let dedicated = folder.join(DESKTOP_MATERIALS_DIR);
    if options.profile == BundleProfile::Desktop && !dedicated.is_dir() {
        return folder.join(MATERIALS_DIR);
    }
    dedicated
}

fn collect_stream_groups(
    folder: &Path,
    options: &BundleOptions,
) -> Result<Vec<StreamGroup>, PackError> {
    let mut groups = Vec::new();
    groups.push(collect_core_group(folder)?);
    match options.profile {
        BundleProfile::Mobile => {
            let dir = resolve_mobile_materials_dir(folder, options);
            groups.push(collect_materials_group(&dir, MATERIALS_DIR, true)?);
        }
        BundleProfile::Desktop => {
            let dir = resolve_desktop_materials_dir(folder, options);
            groups.push(collect_materials_group(&dir, MATERIALS_DIR, true)?);
        }
        BundleProfile::Universal => {
            let mobile_dir = resolve_mobile_materials_dir(folder, options);
            let desktop_dir = resolve_desktop_materials_dir(folder, options);
            groups.push(collect_materials_group(&mobile_dir, MATERIALS_DIR, true)?);
            groups.push(collect_materials_group(
                &desktop_dir,
                DESKTOP_MATERIALS_DIR,
                true,
            )?);
        }
    }
    let mut astc_files = Vec::new();
    collect_files_recursive(
        &folder.join(PACKED_DIR).join(ASTC_DIR),
        &format!("{PACKED_DIR}/{ASTC_DIR}"),
        Some(KTX2_SUFFIX),
        &mut astc_files,
    )?;
    let has_astc = !astc_files.is_empty();
    groups.push(StreamGroup { files: astc_files });
    let include_source_textures = options.profile != BundleProfile::Mobile || !has_astc;
    let mut texture_files = Vec::new();
    collect_files_recursive(
        &folder.join(PACKED_DIR).join(TEXTURES_DIR),
        &format!("{PACKED_DIR}/{TEXTURES_DIR}"),
        Some(KTX2_SUFFIX),
        &mut texture_files,
    )?;
    if include_source_textures {
        collect_files_recursive(
            &folder.join(ASSETS_DIR).join(TEXTURES_DIR),
            &format!("{ASSETS_DIR}/{TEXTURES_DIR}"),
            None,
            &mut texture_files,
        )?;
    }
    groups.push(StreamGroup {
        files: texture_files,
    });
    groups.retain(|group| !group.files.is_empty());
    Ok(groups)
}

fn encode_stream_chunk(raw: Vec<u8>, level: i32) -> Result<EncodedStream, PackError> {
    let uncompressed_len = u32::try_from(raw.len()).map_err(|_| BundleError::LimitExceeded {
        field: "uncompressed_len",
    })?;
    let compressed = zstd::bulk::compress(&raw, level).map_err(|error| PackError::Compress {
        source: Box::new(error),
    })?;
    if compressed.len() < raw.len() {
        Ok(EncodedStream {
            compression: BundleCompression::Zstd,
            payload: compressed,
            uncompressed_len,
        })
    } else {
        Ok(EncodedStream {
            compression: BundleCompression::Raw,
            payload: raw,
            uncompressed_len,
        })
    }
}

fn append_stream_group(
    group: &StreamGroup,
    level: i32,
    seen_paths: &mut BTreeSet<String>,
    streams: &mut Vec<EncodedStream>,
    entries: &mut Vec<BundleEntry>,
) -> Result<usize, PackError> {
    let mut raw = Vec::new();
    let mut raw_bytes = 0usize;
    let mut has_entries = false;
    for file in &group.files {
        if !seen_paths.insert(file.archive_path.clone()) {
            continue;
        }
        let disk_path = &file.disk_path;
        let content = std::fs::read(disk_path).map_err(|error| build_io_error(disk_path, error))?;
        if content.len() > MAX_STREAM_BYTES {
            return Err(PackError::Bundle(BundleError::OutOfBounds {
                offset: 0,
                length: content.len() as u64,
                limit: MAX_STREAM_BYTES as u64,
            }));
        }
        let would_overflow = raw.len().saturating_add(content.len()) > MAX_STREAM_BYTES;
        if has_entries && would_overflow {
            let chunk = std::mem::take(&mut raw);
            raw_bytes = raw_bytes.saturating_add(chunk.len());
            streams.push(encode_stream_chunk(chunk, level)?);
        }
        let count = streams.len();
        let stream_index = u16::try_from(count).map_err(|_| BundleError::LimitExceeded {
            field: "stream_index",
        })?;
        let offset = u32::try_from(raw.len()).map_err(|_| BundleError::LimitExceeded {
            field: "entry_offset",
        })?;
        let length = u32::try_from(content.len()).map_err(|_| BundleError::LimitExceeded {
            field: "entry_length",
        })?;
        raw.extend_from_slice(&content);
        entries.push(BundleEntry {
            path: file.archive_path.clone(),
            stream_index,
            offset,
            length,
        });
        has_entries = true;
    }
    if has_entries {
        raw_bytes = raw_bytes.saturating_add(raw.len());
        streams.push(encode_stream_chunk(raw, level)?);
    }
    Ok(raw_bytes)
}

fn write_bundle_atomic(output: &Path, bytes: &[u8]) -> Result<(), PackError> {
    if let Some(parent) = output.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        create_dir(parent)?;
    }
    let raw_name = output.file_name().and_then(OsStr::to_str);
    let file_name = raw_name.ok_or_else(|| PackError::MissingFileName {
        path: output.to_path_buf(),
    })?;
    let temp = output.with_file_name(format!(".{file_name}.tmp"));
    write_bytes(&temp, bytes)?;
    std::fs::rename(&temp, output).map_err(|error| build_io_error(output, error))
}

pub(crate) fn write_scene_bundle(
    folder: &Path,
    options: &BundleOptions,
) -> Result<BundleReport, PackError> {
    let groups = collect_stream_groups(folder, options)?;
    if groups.is_empty() {
        return Err(PackError::EmptyBundle {
            folder: folder.to_path_buf(),
        });
    }
    let mut streams = Vec::with_capacity(groups.len());
    let mut entries = Vec::new();
    let mut seen_paths = BTreeSet::new();
    let mut raw_bytes = 0usize;
    for group in &groups {
        let added = append_stream_group(
            group,
            options.compression_level,
            &mut seen_paths,
            &mut streams,
            &mut entries,
        )?;
        raw_bytes = raw_bytes.saturating_add(added);
    }
    let bundle_bytes = encode_bundle(&streams, &entries)?;
    let parsed = parse_bundle_index(&bundle_bytes)?;
    if parsed.entries.len() != entries.len() || parsed.streams.len() != streams.len() {
        return Err(PackError::Bundle(BundleError::SizeMismatch {
            expected: entries.len(),
            actual: parsed.entries.len(),
        }));
    }
    write_bundle_atomic(&options.output, &bundle_bytes)?;
    Ok(BundleReport {
        output: options.output.clone(),
        entry_count: entries.len(),
        stream_count: streams.len(),
        raw_bytes,
        bundle_bytes: bundle_bytes.len(),
    })
}

pub(crate) fn format_bundle_report(report: &BundleReport) -> String {
    let ratio = if report.raw_bytes > 0 {
        (report.bundle_bytes as f64 / report.raw_bytes as f64) * 100.0
    } else {
        100.0
    };
    format!(
        "bundled {}: {} entries in {} streams, {} -> {} bytes ({ratio:.1}%)",
        report.output.display(),
        report.entry_count,
        report.stream_count,
        report.raw_bytes,
        report.bundle_bytes
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn options(output: PathBuf) -> BundleOptions {
        BundleOptions {
            output,
            profile: BundleProfile::Mobile,
            compression_level: 3,
            mobile_materials: None,
            desktop_materials: None,
        }
    }

    #[test]
    fn bundle_round_trips_and_rejects_truncation() {
        let streams = [EncodedStream {
            compression: BundleCompression::Raw,
            payload: b"hello".to_vec(),
            uncompressed_len: 5,
        }];
        let entries = [BundleEntry {
            path: "a.txt".to_string(),
            stream_index: 0,
            offset: 0,
            length: 5,
        }];
        let bytes = encode_bundle(&streams, &entries).unwrap();
        let parsed = parse_bundle_index(&bytes).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].path, "a.txt");
        assert!(parse_bundle_index(&bytes[..bytes.len() / 2]).is_err());
    }

    #[test]
    fn bundle_includes_baked_textures_and_datablocks() {
        let root = &std::env::temp_dir().join(format!("sk-pack-bundle-{}", std::process::id()));
        fs::remove_dir_all(root).unwrap_or_default();
        write(root, "materials/a.filamat", b"mat");
        write(root, "packed/textures/0.ktx2", b"ktx");
        write(root, "assets/datablocks/uid.bin", b"mesh");
        let output = root.join("out.skbundle");
        write_scene_bundle(root, &options(output.clone())).unwrap();
        let bytes = fs::read(output).unwrap();
        let paths: Vec<String> = parse_bundle_index(&bytes)
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| entry.path)
            .collect();
        fs::remove_dir_all(root).unwrap_or_default();
        assert!(paths.contains(&"packed/textures/0.ktx2".to_string()));
        assert!(paths.contains(&"assets/datablocks/uid.bin".to_string()));
    }
}
