use crate::model::ScriptValueError;
use godot::builtin::Variant;
use godot::classes::Object;
use godot::obj::{Gd, Inherits};

pub(crate) trait ObjectExt {
    fn read_property(&self, name: &str) -> Variant;
    fn call_script_method(
        &self,
        method: &str,
        arguments: &[Variant],
    ) -> Result<Variant, ScriptValueError>;
    fn is_script_class(&self, class_name: &str) -> bool;
}

impl<T: Inherits<Object>> ObjectExt for Gd<T> {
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
        call.map_err(|_| ScriptValueError::Call {
            method: method.to_owned(),
        })
    }

    fn is_script_class(&self, class_name: &str) -> bool {
        let mut script = self.upcast_ref::<Object>().get_script();
        while let Some(current) = script {
            if current.get_global_name() == class_name {
                return true;
            }
            script = current.get_base_script();
        }
        false
    }
}
