use serde_json::Value as Json;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RawSections {
    pub(crate) sections: HashMap<String, Json>,
}
