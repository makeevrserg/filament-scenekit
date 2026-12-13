use crate::manifest::model::Manifest;
use crate::scene::model::{ClonerScratch, Dirty, GeneratorOutput, GeneratorPlan, ModuleOutput};
use std::collections::HashMap;

const CLONE_COLOR: [f32; 4] = [1.0; 4];

pub(crate) fn build_empty_module_output() -> ModuleOutput {
    ModuleOutput {
        symbol: String::new(),
        datablock: String::new(),
        transforms: Vec::new(),
        motion: None,
        scale_slot: None,
    }
}

pub(crate) fn build_empty_generator_output() -> GeneratorOutput {
    GeneratorOutput {
        id: String::new(),
        node: String::new(),
        modules: Vec::new(),
        revision: 0,
    }
}

pub(crate) fn build_empty_cloner_scratch() -> ClonerScratch {
    ClonerScratch {
        layout: Vec::new(),
        instances: Vec::new(),
        selection: Vec::new(),
        motion: HashMap::new(),
    }
}

pub(crate) fn build_dirty(manifest: &Manifest) -> Dirty {
    Dirty {
        nodes: false,
        effectors: vec![false; manifest.effectors.len()],
        fields: vec![false; manifest.fields.len()],
        generators: vec![false; manifest.generators.len()],
        locals: vec![false; manifest.nodes.len()],
    }
}

pub(crate) fn replace_text(target: &mut String, source: &str) {
    target.clear();
    target.push_str(source);
}

impl ModuleOutput {
    pub fn select_colors(&self) -> impl ExactSizeIterator<Item = [f32; 4]> {
        std::iter::repeat_n(CLONE_COLOR, self.transforms.len())
    }
}

impl Dirty {
    pub(crate) fn clear(&mut self) {
        self.nodes = false;
        self.effectors.fill(false);
        self.fields.fill(false);
        self.generators.fill(false);
        self.locals.fill(false);
    }
}

impl GeneratorPlan {
    pub(crate) fn is_stale(&self, dirty: &Dirty) -> bool {
        self.always
            || dirty.generators[self.generator]
            || self
                .effectors
                .iter()
                .any(|&effector| dirty.effectors[effector])
            || self.fields.iter().any(|&field| dirty.fields[field])
            || self.nodes.iter().any(|&node| dirty.locals[node])
    }
}
