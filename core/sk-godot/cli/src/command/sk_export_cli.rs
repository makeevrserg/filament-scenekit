use crate::usecase::ExportCliUseCase;
use crate::util::build_export_cli_args;
use godot::builtin::{GString, PackedStringArray};
use godot::classes::{ISceneTree, Os, SceneTree};
use godot::obj::{Base, Singleton, WithBaseField};
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = SceneTree, rename = SKExportCli)]
pub struct SkExportCli {
    base: Base<SceneTree>,
}

#[godot_api]
impl ISceneTree for SkExportCli {
    fn initialize(&mut self) {
        let user_arguments: PackedStringArray = Os::singleton().get_cmdline_user_args();
        let arguments: Vec<String> = user_arguments.as_slice().iter().map(GString::to_string).collect();
        let args = build_export_cli_args(&arguments);
        let root = self.base().get_root();
        let exit_code = ExportCliUseCase::new(root).invoke(&args);
        self.base_mut().quit_ex().exit_code(exit_code).done();
    }
}
