use crate::util::build_zero_rotation;
use godot::builtin::{Color, GString, VarArray, VarDictionary, Vector3, vdict};
use godot::classes::Resource;
use godot::meta::ToGodot;
use godot::obj::Base;
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::object::SkManifestBuilder;
use sk_godot_manifest::util::build_name_uuid;

#[derive(GodotClass)]
#[class(tool, init, base = Resource, rename = SKEnvironment)]
pub struct SkEnvironment {
    base: Base<Resource>,
    #[export]
    #[init(val = Color::BLACK)]
    background_color: Color,
    #[export(range = (0.0, 10000000.0, 1.0, or_greater))]
    #[init(val = 38400.0)]
    background_intensity: f64,
    #[export]
    ibl_uid: GString,
    #[export(file = "*.ktx")]
    ibl_ktx: GString,
    #[export(file = "*.ktx")]
    skybox_ktx: GString,
    #[export(range = (0.0, 10000000.0, 1.0, or_greater))]
    #[init(val = 90000.0)]
    ibl_intensity: f64,
    #[export]
    skybox_visible: bool,
    #[export]
    rotation: Vector3,
}

impl SkEnvironment {
    fn build_ibl_entry(&self) -> VarDictionary {
        let uid = self.ibl_uid.to_string();
        let source = vdict! { "type" => "custom", "uid" => &self.ibl_uid };
        vdict! {
            "id" => "environment",
            "uuid" => build_name_uuid(&format!("environment/{uid}")),
            "source" => &source,
            "lights" => true,
            "visible" => self.skybox_visible,
            "opacity" => 1,
            "intensity" => self.ibl_intensity,
            "rotation" => &SkManifestBuilder::vec3(self.rotation),
        }
    }

    fn build_background_entry(&self) -> VarDictionary {
        let source = vdict! {
            "type" => "color",
            "color" => &SkManifestBuilder::rgb(self.background_color),
        };
        vdict! {
            "id" => "background",
            "uuid" => build_name_uuid("environment/background"),
            "source" => &source,
            "lights" => false,
            "visible" => true,
            "opacity" => 1,
            "intensity" => self.background_intensity,
            "rotation" => &build_zero_rotation(),
        }
    }
}

#[godot_api]
impl SkEnvironment {
    #[func]
    fn manifest(&self, mut files_to_copy: VarDictionary) -> VarArray {
        let mut out = VarArray::new();
        if !self.ibl_uid.is_empty() {
            out.push(&self.build_ibl_entry().to_variant());
            let uid = self.ibl_uid.to_string();
            if !self.ibl_ktx.is_empty() {
                files_to_copy.set(format!("assets/ibl/{uid}_ibl.ktx"), &self.ibl_ktx);
            }
            if !self.skybox_ktx.is_empty() {
                files_to_copy.set(format!("assets/ibl/{uid}_skybox.ktx"), &self.skybox_ktx);
            }
        }
        out.push(&self.build_background_entry().to_variant());
        out
    }
}
