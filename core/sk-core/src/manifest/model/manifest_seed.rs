use crate::manifest::model::{CaptureMap, Manifest, ParsedManifest, Sections};
use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeSeed, Deserializer, MapAccess, Visitor};
use std::collections::HashMap;
use std::fmt;

pub(crate) struct ManifestSeed;

impl<'de> DeserializeSeed<'de> for ManifestSeed {
    type Value = ParsedManifest<'de>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for ManifestSeed {
    type Value = ParsedManifest<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a scene manifest object")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        let mut spans = HashMap::new();
        let capture = CaptureMap {
            inner: map,
            key: None,
            spans: &mut spans,
        };
        let manifest = Manifest::deserialize(MapAccessDeserializer::new(capture))?;
        Ok(ParsedManifest {
            manifest,
            sections: Sections { spans },
        })
    }
}
