use crate::manifest::model::{ManifestError, ManifestSeed, ParsedManifest, Sections};
use serde::de::DeserializeSeed as _;
use serde_json::value::RawValue;

pub(crate) fn parse_manifest(json: &str) -> Result<ParsedManifest<'_>, ManifestError> {
    ManifestSeed
        .deserialize(&mut serde_json::Deserializer::from_str(json))
        .map_err(|source| ManifestError::Parse {
            source: Box::new(source),
        })
}

impl<'de> Sections<'de> {
    pub(crate) fn find_span(&self, name: &str) -> Option<&'de RawValue> {
        self.spans.get(name).copied()
    }
}
