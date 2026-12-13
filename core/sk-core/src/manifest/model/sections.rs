use serde_json::value::RawValue;
use std::collections::HashMap;

pub(crate) struct Sections<'de> {
    pub(crate) spans: HashMap<String, &'de RawValue>,
}
