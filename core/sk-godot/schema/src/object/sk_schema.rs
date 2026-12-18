use crate::model::ParamSchema;
use crate::util::{build_nested_params, coerce_param_value};
use godot::builtin::{Callable, GString, VarDictionary, Variant, VariantType};
use godot::obj::EngineEnum;
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, no_init, base = RefCounted, rename = SKSchema)]
pub struct SkSchema {
    schema: ParamSchema,
}

impl SkSchema {
    pub fn wrap(schema: ParamSchema) -> godot::obj::Gd<Self> {
        godot::obj::Gd::from_object(Self { schema })
    }

    pub fn find_path(&self, name: &str) -> Option<String> {
        self.schema.find_entry(name).map(|entry| entry.path.clone())
    }
}

#[godot_api]
impl SkSchema {
    #[func]
    pub fn nested(
        &self,
        values: VarDictionary,
        #[opt(default = false)] only_set: bool,
    ) -> VarDictionary {
        build_nested_params(&self.schema, &values, None, only_set)
    }

    #[func]
    pub fn nested_resolved(
        &self,
        values: VarDictionary,
        resolve: Callable,
        #[opt(default = false)] only_set: bool,
    ) -> VarDictionary {
        build_nested_params(&self.schema, &values, Some(&resolve), only_set)
    }

    #[func]
    fn default_of(&self, name: GString) -> Variant {
        self.schema
            .find_default(&name.to_string())
            .unwrap_or_default()
    }

    #[func]
    fn path_of(&self, name: GString) -> GString {
        GString::from(
            self.find_path(&name.to_string())
                .unwrap_or_default()
                .as_str(),
        )
    }

    #[func]
    fn coerce(kind: i64, value: Variant) -> Variant {
        let variant_type = VariantType::from_ord(kind as i32);
        coerce_param_value(variant_type, value)
    }
}
