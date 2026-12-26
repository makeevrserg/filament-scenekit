use crate::model::ImagePixels;
use godot::builtin::Rid;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub(crate) struct TextureCache {
    images: HashMap<Rid, Arc<ImagePixels>>,
}

impl TextureCache {
    pub(crate) fn new() -> Self {
        Self {
            images: HashMap::new(),
        }
    }

    pub(crate) fn find(&self, storage: Rid) -> Option<Arc<ImagePixels>> {
        self.images.get(&storage).cloned()
    }

    pub(crate) fn save(&mut self, storage: Rid, pixels: Arc<ImagePixels>) {
        self.images.insert(storage, pixels);
    }

    pub(crate) fn remove_unused(&mut self, used: &HashSet<Rid>) {
        self.images.retain(|storage, _| used.contains(storage));
    }
}
