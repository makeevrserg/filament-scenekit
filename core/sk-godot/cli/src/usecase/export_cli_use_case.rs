use crate::model::ExportCliArgs;
use crate::util::read_report_section;
use godot::builtin::{GString, PackedStringArray, VarDictionary, Variant};
use godot::classes::{Node, PackedScene, ResourceLoader, Window};
use godot::global::{godot_error, godot_print};
use godot::obj::{Gd, Singleton};
use sk_godot_audit::object::SkPerfAudit;
use sk_godot_export::object::SkExporter;
use sk_godot_scene::node::SkScene;
use sk_godot_scene::util::find_scenekit_scene;
use sk_godot_scriptvalue::util::VarDictionaryExt;

pub(crate) struct ExportCliUseCase {
    root: Gd<Window>,
}

impl ExportCliUseCase {
    pub(crate) fn new(root: Gd<Window>) -> Self {
        Self { root }
    }

    fn print_tool_exit(label: &str, section: &VarDictionary) {
        if section.is_empty() {
            return;
        }
        let code = section.resolve_entry("code", Variant::nil()).stringify();
        let output = section.resolve_entry("output", "").stringify();
        godot_print!("{label} exit {code} {output}");
    }

    fn print_export_report(report: &VarDictionary) {
        let audit = read_report_section(report, "audit");
        if !audit.is_empty() {
            let summary = read_report_section(&audit, "summary");
            let text = SkPerfAudit::format_summary(summary.upcast_any_dictionary());
            godot_print!("mobile budget: {text}");
        }
        let warnings = report
            .resolve_entry("warnings", PackedStringArray::new())
            .try_to::<PackedStringArray>()
            .unwrap_or_default();
        for warning in warnings.as_slice() {
            godot_print!("warning: {warning}");
        }
        let dir = report.resolve_entry("dir", "").stringify();
        let is_ok = report.resolve_entry("ok", false).booleanize();
        let status = if is_ok { "ok" } else { "FAILED" };
        godot_print!("exported to {dir}: {status}");
        let bundle = report.resolve_entry("bundle", "").stringify();
        if !bundle.is_empty() {
            godot_print!("bundle: {bundle}");
        }
        Self::print_tool_exit("matgen", &read_report_section(report, "matgen"));
        Self::print_tool_exit(
            "matgen mobile",
            &read_report_section(report, "matgen_mobile"),
        );
        Self::print_tool_exit("pack", &read_report_section(report, "pack"));
        Self::print_tool_exit(
            "first frame",
            &read_report_section(report, "first_frame"),
        );
    }

    fn load_scene_node(scene_path: &str) -> Option<Gd<Node>> {
        let resource = ResourceLoader::singleton().load(scene_path)?;
        let packed = resource.try_cast::<PackedScene>().ok()?;
        packed.instantiate()
    }

    fn find_loaded_scene(&self, scene_path: &str) -> Option<Gd<Node>> {
        self.root
            .get_children()
            .iter_shared()
            .find(|child| child.get_scene_file_path() == scene_path)
    }

    fn attach_scene_node(&mut self, scene_path: &str) -> Option<Gd<Node>> {
        if let Some(loaded) = self.find_loaded_scene(scene_path) {
            return Some(loaded);
        }
        let instance = Self::load_scene_node(scene_path)?;
        self.root.add_child(&instance);
        Some(instance)
    }

    pub(crate) fn invoke(&mut self, args: &ExportCliArgs) -> i32 {
        let Some(scene_path) = args.positional.first() else {
            godot_error!("{}", Self::EXPORT_CLI_USAGE);
            return Self::EXIT_USAGE;
        };
        let Some(instance) = self.attach_scene_node(scene_path) else {
            godot_error!("cannot load {scene_path}");
            return Self::EXIT_USAGE;
        };
        let Some(scene) = find_scenekit_scene(&instance) else {
            godot_error!("no SKScene in {scene_path}");
            return Self::EXIT_USAGE;
        };
        let out_path = args.positional.get(1).cloned().unwrap_or_default();
        let scene_name = GString::from(&scene.get_name());
        if out_path.is_empty() && SkExporter::output_dir(scene_name).is_empty() {
            godot_error!(
                "no output path: pass <out_dir> or <bundle.sks> after the scene, or set SCENEKIT_ROOT\n{}",
                Self::EXPORT_CLI_USAGE
            );
            return Self::EXIT_USAGE;
        }
        let report = SkExporter::export_content(
            Some(scene.clone()),
            SkScene::content_of(&scene),
            GString::from(out_path.as_str()),
            args.run_matgen,
        );
        Self::print_export_report(&report);
        if report.resolve_entry("ok", false).booleanize() {
            Self::EXIT_OK
        } else {
            Self::EXIT_EXPORT_FAILED
        }
    }

    const EXPORT_CLI_USAGE: &'static str = "usage: godot --headless --path <project> --main-loop SKExportCli <scene.tscn> -- <scene.tscn> [out_dir|bundle.sks] [--no-matgen]";
    const EXIT_OK: i32 = 0;
    const EXIT_EXPORT_FAILED: i32 = 1;
    const EXIT_USAGE: i32 = 2;
}
