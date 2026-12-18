use crate::model::{EntryInput, ParamDefault, ParamSchema};
use godot::builtin::{Color, Variant, VariantType, Vector3, Vector3i};
use godot::register::info::PropertyHint;

const FLOAT_RANGE: &str = "-1000000,1000000,0.0001,or_greater,or_less";

impl ParamSchema {
    pub(crate) fn with_float_path(self, name: &str, default: f64, path: &str) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::FLOAT,
            default: ParamDefault::Float(default),
            hint: PropertyHint::RANGE,
            hint_string: FLOAT_RANGE,
            path,
        })
    }

    pub fn with_float(self, name: &str, default: f64) -> Self {
        self.with_float_path(name, default, "")
    }

    pub(crate) fn with_int_path(
        self,
        name: &str,
        default: i64,
        range_hint: &str,
        path: &str,
    ) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::INT,
            default: ParamDefault::Int(default),
            hint: PropertyHint::RANGE,
            hint_string: range_hint,
            path,
        })
    }

    pub fn with_int(self, name: &str, default: i64, range_hint: &str) -> Self {
        self.with_int_path(name, default, range_hint, "")
    }

    pub(crate) fn with_bool_path(self, name: &str, default: bool, path: &str) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::BOOL,
            default: ParamDefault::Bool(default),
            hint: PropertyHint::NONE,
            hint_string: "",
            path,
        })
    }

    pub fn with_bool(self, name: &str, default: bool) -> Self {
        self.with_bool_path(name, default, "")
    }

    pub fn with_text(self, name: &str, default: &str) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::STRING,
            default: ParamDefault::Text(default.to_owned()),
            hint: PropertyHint::NONE,
            hint_string: "",
            path: "",
        })
    }

    pub fn with_options_path(
        self,
        name: &str,
        options: &[&str],
        default: &str,
        path: &str,
    ) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::STRING,
            default: ParamDefault::Text(default.to_owned()),
            hint: PropertyHint::ENUM,
            hint_string: &options.join(","),
            path,
        })
    }

    pub fn with_options(self, name: &str, options: &[&str], default: &str) -> Self {
        self.with_options_path(name, options, default, "")
    }

    pub fn with_vec3(self, name: &str, default: Vector3) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::VECTOR3,
            default: ParamDefault::Vec3(default),
            hint: PropertyHint::NONE,
            hint_string: "",
            path: "",
        })
    }

    pub(crate) fn with_vec3i(self, name: &str, default: Vector3i) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::VECTOR3I,
            default: ParamDefault::Vec3i(default),
            hint: PropertyHint::NONE,
            hint_string: "",
            path: "",
        })
    }

    pub fn with_color(self, name: &str, default: Color) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::COLOR,
            default: ParamDefault::Color(default),
            hint: PropertyHint::COLOR_NO_ALPHA,
            hint_string: "",
            path: "",
        })
    }

    pub(crate) fn with_node(self, name: &str) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::NODE_PATH,
            default: ParamDefault::EmptyNodePath,
            hint: PropertyHint::NODE_PATH_VALID_TYPES,
            hint_string: "",
            path: "",
        })
    }

    pub fn with_resource(self, name: &str, resource_type: &str) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::OBJECT,
            default: ParamDefault::Empty,
            hint: PropertyHint::RESOURCE_TYPE,
            hint_string: resource_type,
            path: "",
        })
    }

    pub(crate) fn with_packed_strings(self, name: &str) -> Self {
        self.add_entry(EntryInput {
            name,
            kind: VariantType::PACKED_STRING_ARRAY,
            default: ParamDefault::EmptyStrings,
            hint: PropertyHint::NONE,
            hint_string: "",
            path: "",
        })
    }

    pub fn merged(mut self, other: &ParamSchema) -> Self {
        for entry in other.entries() {
            self = self.add_entry(EntryInput {
                name: &entry.name,
                kind: entry.kind,
                default: entry.default.clone(),
                hint: entry.hint,
                hint_string: &entry.hint_string,
                path: &entry.path,
            });
        }
        self
    }

    pub(crate) fn find_default(&self, name: &str) -> Option<Variant> {
        let entry = self.find_entry(name)?;
        entry.default.to_param_variant()
    }
}
