use crate::model::ParamDefault;
use godot::builtin::VariantType;
use godot::register::info::PropertyHint;

pub(crate) struct EntryInput<'a> {
    pub(crate) name: &'a str,
    pub(crate) kind: VariantType,
    pub(crate) default: ParamDefault,
    pub(crate) hint: PropertyHint,
    pub(crate) hint_string: &'a str,
    pub(crate) path: &'a str,
}
