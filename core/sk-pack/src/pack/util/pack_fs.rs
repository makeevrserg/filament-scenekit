use crate::pack::model::PackError;
use serde_json::Value;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) const PACKED_DIR: &str = "packed";
pub(crate) const STAGING_DIR: &str = "packed.tmp";
pub(crate) const MANIFEST_FILE: &str = "manifest.json";
pub(crate) const TIMELINES_FILE: &str = "timelines.skanim";
pub(crate) const TEXTURES_DIR: &str = "textures";
pub(crate) const ASTC_DIR: &str = "astc";
pub(crate) const WORK_DIR: &str = "astc-work";
pub(crate) const MESHES_DIR: &str = "meshes";
pub(crate) const CURLS_DIR: &str = "curls";
pub(crate) const MATERIALS_DIR: &str = "materials";
const PARAMS_SUFFIX: &str = ".params.json";

pub(crate) fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), PackError> {
    std::fs::write(path, bytes).map_err(|error| PackError::Io {
        path: path.to_path_buf(),
        source: Box::new(error),
    })
}

pub(crate) fn create_dir(path: &Path) -> Result<(), PackError> {
    std::fs::create_dir_all(path).map_err(|error| PackError::Io {
        path: path.to_path_buf(),
        source: Box::new(error),
    })
}

pub(crate) fn remove_dir(path: &Path) -> Result<(), PackError> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(PackError::Io {
            path: path.to_path_buf(),
            source: Box::new(error),
        }),
    }
}

pub(crate) fn read_json(path: &Path) -> Result<Value, PackError> {
    let text = std::fs::read_to_string(path).map_err(|error| PackError::Io {
        path: path.to_path_buf(),
        source: Box::new(error),
    })?;
    serde_json::from_str(&text).map_err(|error| PackError::ParseJson {
        path: path.to_path_buf(),
        source: Box::new(error),
    })
}

pub(crate) fn list_params(materials: &Path) -> Result<Vec<PathBuf>, PackError> {
    let entries = match std::fs::read_dir(materials) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(PackError::Io {
                path: materials.to_path_buf(),
                source: Box::new(error),
            });
        }
    };
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|error| PackError::Io {
                path: materials.to_path_buf(),
                source: Box::new(error),
            })?
            .path();
        if path.to_string_lossy().ends_with(PARAMS_SUFFIX) {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

pub(crate) fn set_json_field(
    tree: &mut Value,
    path: &[&str],
    index: usize,
    key: &str,
    value: Value,
) -> Result<(), PackError> {
    let mut node = tree;
    for part in path {
        node = node.get_mut(*part).ok_or_else(|| PackError::MissingField {
            part: (*part).to_string(),
        })?;
    }
    let entry = node
        .get_mut(index)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| PackError::InvalidEntry {
            path: path.join("/"),
            index,
        })?;
    entry.insert(key.to_string(), value);
    Ok(())
}
