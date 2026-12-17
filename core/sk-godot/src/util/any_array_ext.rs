use godot::builtin::{AnyArray, VarArray};

pub(crate) trait AnyArrayExt {
    fn into_var_array(self) -> VarArray;
}

impl AnyArrayExt for AnyArray {
    fn into_var_array(self) -> VarArray {
        self.try_cast_var_array()
            .unwrap_or_else(|typed_array| typed_array.iter_shared().collect())
    }
}
