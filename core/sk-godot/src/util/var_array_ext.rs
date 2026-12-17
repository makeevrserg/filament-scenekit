use crate::model::ScriptValueError;
use godot::builtin::{VarArray, Variant};

pub(crate) trait VarArrayExt {
    fn read_element(&self, index: usize) -> Result<Variant, ScriptValueError>;
}

impl VarArrayExt for VarArray {
    fn read_element(&self, index: usize) -> Result<Variant, ScriptValueError> {
        self.get(index).ok_or(ScriptValueError::Index {
            index,
            size: self.len(),
        })
    }
}
