use crate::manifest::model::{ManifestError, Sections};
use crate::timeline::model::{Channels, RawSections};
use serde_json::Value as Json;
use std::collections::{HashMap, HashSet};

pub(crate) fn create_raw_sections(
    spans: &Sections<'_>,
    channels: &Channels,
) -> Result<RawSections, ManifestError> {
    let wanted: HashSet<&str> = channels
        .keys
        .iter()
        .filter_map(|key| key.target.trim_start_matches('/').split('/').next())
        .collect();
    let mut sections = HashMap::new();
    for name in wanted {
        let Some(span) = spans.find_span(name) else {
            continue;
        };
        let raw_json = serde_json::from_str::<Json>(span.get());
        let parsed = raw_json.map_err(|source| ManifestError::Parse {
            source: Box::new(source),
        })?;
        sections.insert(name.to_string(), parsed);
    }
    Ok(RawSections { sections })
}

impl RawSections {
    pub(crate) fn find_section(&self, key: &str) -> Option<&Json> {
        self.sections.get(key)
    }
}
