use crate::model::{EntryInput, ParamDefault};
use godot::builtin::VariantType;
use godot::register::info::PropertyHint;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct ParamSchema {
    entries: Vec<ParamEntry>,
    index: HashMap<String, usize>,
}

impl ParamSchema {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            index: HashMap::new(),
        }
    }

    pub fn entries(&self) -> &[ParamEntry] {
        &self.entries
    }

    pub fn find_entry(&self, name: &str) -> Option<&ParamEntry> {
        self.index
            .get(name)
            .and_then(|position| self.entries.get(*position))
    }

    pub(crate) fn add_entry(mut self, input: EntryInput<'_>) -> Self {
        if self.index.contains_key(input.name) {
            return self;
        }
        let path = if input.path.is_empty() {
            input.name
        } else {
            input.path
        };
        self.index.insert(input.name.to_owned(), self.entries.len());
        self.entries.push(ParamEntry {
            name: input.name.to_owned(),
            kind: input.kind,
            default: input.default,
            hint: input.hint,
            hint_string: input.hint_string.to_owned(),
            path: path.to_owned(),
        });
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamEntry {
    pub name: String,
    pub kind: VariantType,
    pub default: ParamDefault,
    pub hint: PropertyHint,
    pub hint_string: String,
    pub(crate) path: String,
}
