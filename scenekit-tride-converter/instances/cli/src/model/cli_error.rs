use scenekit_tride_converter_manifest::model::ConversionError;

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("usage: scenekit-tride-converter <input-manifest.json> [output-manifest.json]")]
    InvalidArguments,
    #[error(transparent)]
    Conversion(#[from] ConversionError),
}
