use crate::model::ConversionError;
use crate::util::convert_manifest_json;
use std::fs;
use std::path::Path;

pub fn convert_manifest_file(input_path: &Path, output_path: &Path) -> Result<(), ConversionError> {
    let read_result = fs::read_to_string(input_path);
    let raw = read_result.map_err(|source| ConversionError::ReadFile {
        path: input_path.to_path_buf(),
        source: Box::new(source),
    })?;
    let converted = convert_manifest_json(&raw)?;
    fs::write(output_path, converted).map_err(|source| ConversionError::WriteFile {
        path: output_path.to_path_buf(),
        source: Box::new(source),
    })
}
