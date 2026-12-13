use crate::mesh::model::{MeshError, SliceReader};
use sk_core::manifest::model::Accessor;
use std::collections::HashMap;
use std::path::Path;

impl SliceReader {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            files: HashMap::new(),
        }
    }

    pub(crate) fn read(&mut self, accessor: &Accessor) -> Result<Option<Vec<u8>>, MeshError> {
        let Some(data) = accessor.data.as_ref().filter(|data| !data.uri.is_empty()) else {
            return Ok(None);
        };
        let Some(length) = data.byte_length else {
            return Ok(None);
        };
        if !self.files.contains_key(&data.uri) {
            let path = self.root.join(&data.uri);
            let bytes = std::fs::read(&path).map_err(|error| MeshError::ReadFile {
                path,
                source: Box::new(error),
            })?;
            self.files.insert(data.uri.clone(), bytes);
        }
        let file = self
            .files
            .get(&data.uri)
            .ok_or_else(|| MeshError::NotLoaded {
                uri: data.uri.clone(),
            })?;
        let start = data.byte_offset as usize;
        let end = start + length as usize;
        file.get(start..end)
            .map(<[u8]>::to_vec)
            .map(Some)
            .ok_or_else(|| MeshError::SliceOutOfRange {
                uri: data.uri.clone(),
                start,
                end,
            })
    }
}
