use crate::util::select_render_settings_schema;
use godot::builtin::{GString, StringName, VarDictionary, Variant, vdict};
use godot::classes::{IResource, Resource};
use godot::global::is_equal_approx;
use godot::obj::{Base, Gd, WithBaseField};
use godot::register::info::PropertyInfo;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::build_random_uuid;
use sk_godot_schema::model::ParamSchema;
use sk_godot_schema::object::SkSchema;
use sk_godot_schema::util::{assign_param, build_nested_params, build_param_properties, read_param};

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKRenderSettings)]
pub struct SkRenderSettings {
    base: Base<Resource>,
    #[export]
    uid: GString,
    values: VarDictionary,
}

impl SkRenderSettings {
    fn select_schema(&self) -> ParamSchema {
        select_render_settings_schema()
    }

    fn is_default_saturation(&self) -> bool {
        let saturation = self
            .values
            .get("toneMapping/saturation")
            .and_then(|value| value.try_to::<f64>().ok())
            .unwrap_or(1.0);
        is_equal_approx(saturation, 1.0)
    }

    fn append_fixed_options(out: &mut VarDictionary) {
        out.set("qualityPreset", "CUSTOM");
        let vsm = vdict! {
            "anisotropy" => 0,
            "mipmapping" => false,
            "msaaSamples" => 1,
            "highPrecision" => false,
            "minVarianceScale" => 0.5,
            "lightBleedReduction" => 0.15,
        };
        out.set("vsmShadowOptions", &vsm);
        let soft = vdict! { "penumbraScale" => 1, "penumbraRatioScale" => 1 };
        out.set("softShadowOptions", &soft);
        let dynamic = vdict! {
            "enabled" => false,
            "minScale" => 0.5,
            "maxScale" => 1,
            "quality" => "LOW",
        };
        out.set("dynamicResolution", &dynamic);
    }
}

#[godot_api]
impl SkRenderSettings {
    #[func]
    fn ensure_uid(&mut self) {
        if self.uid.is_empty() {
            self.uid = GString::from(&build_random_uuid());
        }
    }

    #[func]
    fn param_values(&self) -> VarDictionary {
        self.values.clone()
    }

    #[func]
    fn param_schema(&self) -> Gd<SkSchema> {
        SkSchema::wrap(self.select_schema())
    }

    #[func]
    fn schema() -> Gd<SkSchema> {
        SkSchema::wrap(select_render_settings_schema())
    }

    #[func]
    fn manifest(&self) -> VarDictionary {
        let mut out = build_nested_params(&self.select_schema(), &self.values, None, false);
        if self.is_default_saturation() {
            let tone_mapping = out
                .get("toneMapping")
                .and_then(|value| value.try_to::<VarDictionary>().ok());
            if let Some(mut tone_mapping) = tone_mapping {
                tone_mapping.remove("saturation");
            }
        }
        Self::append_fixed_options(&mut out);
        out
    }
}

#[godot_api]
impl IResource for SkRenderSettings {
    fn on_get(&self, property: StringName) -> Option<Variant> {
        read_param(&self.values, &self.select_schema(), &property.to_string())
    }

    fn on_set(&mut self, property: StringName, value: Variant) -> bool {
        let key = property.to_string();
        let schema = self.select_schema();
        let assigned = assign_param(&mut self.values, &schema, &key, value);
        if assigned {
            self.base_mut().emit_changed();
        }
        assigned
    }

    fn on_get_property_list(&mut self) -> Vec<PropertyInfo> {
        build_param_properties(&self.select_schema(), &self.values, true, "")
    }

    fn on_property_get_revert(&self, property: StringName) -> Option<Variant> {
        let schema = self.select_schema();
        let entry = schema.find_entry(&property.to_string())?;
        Some(entry.default.to_param_variant().unwrap_or_default())
    }
}
