use crate::model::ScriptValueError;
use crate::util::{AnyArrayExt, AnyDictionaryExt, GdExt};
use godot::builtin::{
    AnyArray, AnyDictionary, GString, VarArray, VarDictionary, Variant, VariantOperator,
    VariantType,
};
use godot::classes::Object;
use godot::global::type_convert;
use godot::meta::ToGodot;
use godot::obj::{EngineEnum, Gd};

pub trait VariantExt {
    fn convert_script_number(
        &self,
        target: VariantType,
        expected: &'static str,
    ) -> Result<Variant, ScriptValueError>;
    fn to_script_float(&self) -> Result<f64, ScriptValueError>;
    fn to_script_int(&self) -> Result<i64, ScriptValueError>;
    fn to_script_bool(&self) -> Result<bool, ScriptValueError>;
    fn to_script_string(&self) -> Result<String, ScriptValueError>;
    fn to_script_array(&self) -> Result<VarArray, ScriptValueError>;
    fn to_script_dictionary(&self) -> Result<VarDictionary, ScriptValueError>;
    fn compare_text(&self, text: &str) -> Result<bool, ScriptValueError>;
    fn to_object(&self) -> Option<Gd<Object>>;
    fn is_sk_object(&self, class_name: &str) -> bool;
}

impl VariantExt for Variant {
    fn convert_script_number(
        &self,
        target: VariantType,
        expected: &'static str,
    ) -> Result<Variant, ScriptValueError> {
        let source = self.get_type();
        let is_convertible = source == VariantType::INT
            || source == VariantType::FLOAT
            || source == VariantType::BOOL
            || source == VariantType::STRING;
        if !is_convertible {
            return Err(ScriptValueError::Convert {
                expected,
                found: source,
            });
        }
        Ok(type_convert(self, i64::from(target.ord())))
    }

    fn to_script_float(&self) -> Result<f64, ScriptValueError> {
        let converted = self.convert_script_number(VariantType::FLOAT, "float")?;
        converted
            .try_to::<f64>()
            .map_err(|error| ScriptValueError::ConvertFailed {
                expected: "float",
                found: converted.get_type(),
                source: error.into_erased().into(),
            })
    }

    fn to_script_int(&self) -> Result<i64, ScriptValueError> {
        let converted = self.convert_script_number(VariantType::INT, "int")?;
        converted
            .try_to::<i64>()
            .map_err(|error| ScriptValueError::ConvertFailed {
                expected: "int",
                found: converted.get_type(),
                source: error.into_erased().into(),
            })
    }

    fn to_script_bool(&self) -> Result<bool, ScriptValueError> {
        let source = self.get_type();
        let is_convertible = source == VariantType::BOOL
            || source == VariantType::INT
            || source == VariantType::FLOAT;
        if !is_convertible {
            return Err(ScriptValueError::Convert {
                expected: "bool",
                found: source,
            });
        }
        Ok(self.booleanize())
    }

    fn to_script_string(&self) -> Result<String, ScriptValueError> {
        let source = self.get_type();
        let is_text = source == VariantType::STRING
            || source == VariantType::STRING_NAME
            || source == VariantType::NODE_PATH;
        if !is_text {
            return Err(ScriptValueError::Convert {
                expected: "String",
                found: source,
            });
        }
        Ok(self.stringify().to_string())
    }

    fn to_script_array(&self) -> Result<VarArray, ScriptValueError> {
        let conversion = if self.get_type() == VariantType::ARRAY {
            self.try_to::<AnyArray>().map(AnyArrayExt::into_var_array)
        } else {
            self.try_to_relaxed::<VarArray>()
        };
        conversion.map_err(|error| ScriptValueError::ConvertFailed {
            expected: "Array",
            found: self.get_type(),
            source: error.into_erased().into(),
        })
    }

    fn to_script_dictionary(&self) -> Result<VarDictionary, ScriptValueError> {
        let conversion = if self.get_type() == VariantType::DICTIONARY {
            self.try_to::<AnyDictionary>()
                .map(AnyDictionaryExt::into_var_dictionary)
        } else {
            self.try_to_relaxed::<VarDictionary>()
        };
        conversion.map_err(|error| ScriptValueError::ConvertFailed {
            expected: "Dictionary",
            found: self.get_type(),
            source: error.into_erased().into(),
        })
    }

    fn compare_text(&self, text: &str) -> Result<bool, ScriptValueError> {
        let text_variant = GString::from(text).to_variant();
        let equality = self.evaluate(&text_variant, VariantOperator::EQUAL);
        equality
            .map(|result| result.booleanize())
            .ok_or(ScriptValueError::Compare {
                found: self.get_type(),
            })
    }

    fn to_object(&self) -> Option<Gd<Object>> {
        self.try_to::<Gd<Object>>().ok()
    }

    fn is_sk_object(&self, class_name: &str) -> bool {
        self.to_object()
            .is_some_and(|object| object.is_sk_class(class_name))
    }
}
