use crate::model::ScriptValueError;
use godot::builtin::Variant;
use godot::classes::Object;
use godot::obj::{Gd, Inherits};

pub trait GdExt {
    fn read_property(&self, name: &str) -> Variant;
    fn call_script_method(
        &self,
        method: &str,
        arguments: &[Variant],
    ) -> Result<Variant, ScriptValueError>;
    fn is_sk_class(&self, class_name: &str) -> bool;
}

impl<T: Inherits<Object>> GdExt for Gd<T> {
    fn read_property(&self, name: &str) -> Variant {
        self.upcast_ref::<Object>().get(name)
    }

    fn call_script_method(
        &self,
        method: &str,
        arguments: &[Variant],
    ) -> Result<Variant, ScriptValueError> {
        let mut object = self.clone().upcast::<Object>();
        let call = object.try_call(method, arguments);
        call.map_err(|error| ScriptValueError::CallFailed {
            method: method.to_owned(),
            source: error.into(),
        })
    }

    fn is_sk_class(&self, class_name: &str) -> bool {
        self.upcast_ref::<Object>().is_class(class_name)
    }
}
