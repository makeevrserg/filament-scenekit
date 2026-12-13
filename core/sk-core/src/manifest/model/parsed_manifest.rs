use crate::manifest::model::{Manifest, Sections};

pub(crate) struct ParsedManifest<'de> {
    pub(crate) manifest: Manifest,
    pub(crate) sections: Sections<'de>,
}
