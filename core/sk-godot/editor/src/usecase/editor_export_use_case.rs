use crate::node::SkExportDialog;
use crate::util::{print_first_frame, read_matgen_section};
use godot::builtin::{GString, PackedStringArray, VarDictionary};
use godot::classes::EditorInterface;
use godot::global::{godot_error, godot_print, godot_warn};
use godot::meta::ToGodot;
use godot::obj::Gd;
use sk_godot_export::object::SkExporter;
use sk_godot_scene::node::SkScene;
use sk_godot_scene::util::find_edited_scene;
use sk_godot_scriptvalue::util::VarDictionaryExt;

pub(crate) struct EditorExportUseCase {
    editor: Gd<EditorInterface>,
}

impl EditorExportUseCase {
    pub(crate) fn new(editor: Gd<EditorInterface>) -> Self {
        Self { editor }
    }

    fn print_editor_report(report: &VarDictionary) {
        let warnings = report
            .resolve_entry("warnings", PackedStringArray::new())
            .try_to::<PackedStringArray>()
            .unwrap_or_default();
        for warning in warnings.as_slice() {
            godot_warn!("SceneKit: {warning}");
        }
        let matgen = read_matgen_section(report);
        let code = matgen.resolve_entry("code", "skipped");
        let dir = report.resolve_entry("dir", "").stringify();
        let status = if report.resolve_entry("ok", false).booleanize() {
            "ok"
        } else {
            "FAILED"
        };
        godot_print!(
            "SceneKit: exported to {dir} ({status}), matgen exit {}",
            code.stringify()
        );
        let failed = matgen.resolve_entry("code", 0) != 0.to_variant();
        if failed {
            godot_error!(
                "SceneKit matgen: {}",
                matgen.resolve_entry("output", "").stringify()
            );
        }
        print_first_frame(report);
    }

    pub(crate) fn invoke(&self) {
        let scene = self
            .editor
            .get_edited_scene_root()
            .and_then(|root| find_edited_scene(&root));
        let Some(scene) = scene else {
            godot_error!("SceneKit: the open scene has no SKScene node");
            return;
        };
        let scene_name = GString::from(&scene.get_name());
        if SkExporter::output_dir(scene_name).is_empty() {
            if let Some(host) = self.editor.get_base_control() {
                let scale = f64::from(self.editor.get_editor_scale());
                SkExportDialog::open(host.upcast(), scene, GString::new(), true, scale);
            }
            return;
        }
        let report = SkExporter::export_content(
            Some(scene.clone()),
            SkScene::content_of(&scene), GString::new(), true);
        Self::print_editor_report(&report);
    }
}
