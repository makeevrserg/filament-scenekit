use crate::util::{build_initial_export_report, print_first_frame};
use godot::builtin::{
    Callable, Color, GString, PackedStringArray, VarArray, VarDictionary, Vector2i,
};
use godot::classes::control::SizeFlags;
use godot::classes::file_dialog::{Access, FileMode};
use godot::classes::text_edit::LineWrappingMode;
use godot::classes::text_server::OverrunBehavior;
use godot::classes::{
    AcceptDialog, DirAccess, EditorInterface, Engine, FileDialog, IAcceptDialog, Label, Node,
    Node3D, Os, ProgressBar, TextEdit, Time, VBoxContainer,
};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, NewAlloc, NewGd, Singleton, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_export::object::{SkExporter, SkExportJob};
use sk_godot_manifest::util::ManifestReadExt;
use sk_godot_scene::node::SkScene;
use std::ops::Mul;
use std::time::Duration;

#[derive(GodotClass)]
#[class(tool, init, base = AcceptDialog, rename = SKExportDialog)]
pub struct SkExportDialog {
    base: Base<AcceptDialog>,
    #[init(val = 1.0)]
    ui_scale: f64,
    scene: Option<Gd<Node3D>>,
    #[init(val = true)]
    run_matgen: bool,
    #[init(val = ExportPhase::Idle)]
    phase: ExportPhase,
    is_running: bool,
    plan: VarDictionary,
    exporter: Option<Gd<SkExporter>>,
    built: VarDictionary,
    #[init(val = build_initial_export_report())]
    report: VarDictionary,
    warnings: PackedStringArray,
    audit: VarDictionary,
    image_index: i64,
    image_count: i64,
    job: Option<Gd<SkExportJob>>,
    #[init(val = -1)]
    job_step_index: i64,
    step_started: Duration,
    export_started: Duration,
    current_step_label: GString,
    #[init(val = 1)]
    current_step_num: i64,
    #[init(val = 6)]
    total_steps: i64,
    picker: Option<Gd<FileDialog>>,
    step_label: Option<Gd<Label>>,
    progress_bar: Option<Gd<ProgressBar>>,
    detail_label: Option<Gd<Label>>,
    error_box: Option<Gd<TextEdit>>,
}

impl SkExportDialog {
    fn scaled(&self, value: f64) -> i32 {
        value.mul(self.ui_scale).round() as i32
    }

    fn compact_size(&self) -> Vector2i {
        Vector2i::new(self.scaled(460.0), self.scaled(150.0))
    }

    fn error_size(&self) -> Vector2i {
        Vector2i::new(self.scaled(520.0), self.scaled(340.0))
    }

    fn build_ui(&mut self) {
        let mut root = VBoxContainer::new_alloc();
        root.add_theme_constant_override("separation", self.scaled(8.0));
        let mut step_label = Label::new_alloc();
        step_label.set_text("Preparing export...");
        step_label.set_text_overrun_behavior(OverrunBehavior::TRIM_ELLIPSIS);
        root.add_child(&step_label);
        let mut progress_bar = ProgressBar::new_alloc();
        progress_bar.set_min(0.0);
        progress_bar.set_max(100.0);
        progress_bar.set_value(0.0);
        progress_bar.set_show_percentage(true);
        root.add_child(&progress_bar);
        let mut detail_label = Label::new_alloc();
        detail_label.set_text_overrun_behavior(OverrunBehavior::TRIM_ELLIPSIS);
        detail_label.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.72));
        root.add_child(&detail_label);
        let mut error_box = TextEdit::new_alloc();
        error_box.set_editable(false);
        error_box.set_line_wrapping_mode(LineWrappingMode::BOUNDARY);
        error_box.set_v_size_flags(SizeFlags::EXPAND_FILL);
        error_box.set_visible(false);
        root.add_child(&error_box);
        self.base_mut().add_child(&root);
        self.step_label = Some(step_label);
        self.progress_bar = Some(progress_bar);
        self.detail_label = Some(detail_label);
        self.error_box = Some(error_box);
    }

    fn configure(&mut self, ui_scale: f64) {
        self.ui_scale = ui_scale.max(1.0);
        let this = self.to_gd();
        let cancel_callable = Callable::from_object_method(&this, "on_cancel_or_close");
        let mut base = self.base_mut();
        base.set_title("Exporting SceneKit Scene");
        base.set_exclusive(true);
        base.set_transient(true);
        base.set_hide_on_ok(false);
        base.set_ok_button_text("Cancel");
        base.connect("confirmed", &cancel_callable);
        base.connect("canceled", &cancel_callable);
        base.connect("close_requested", &cancel_callable);
        drop(base);
        self.build_ui();
    }

    fn load_remembered_destination() -> GString {
        if !Engine::singleton().is_editor_hint() {
            return GString::new();
        }
        let remembered = EditorInterface::singleton()
            .get_editor_settings()
            .map(|settings| {
                settings.get_project_metadata(Self::METADATA_SECTION, Self::METADATA_EXPORT_PATH)
            });
        match remembered {
            Some(value) if !value.is_nil() => value.stringify(),
            _ => GString::new(),
        }
    }

    fn remember_destination(path: &GString) {
        if !Engine::singleton().is_editor_hint() {
            return;
        }
        if let Some(mut settings) = EditorInterface::singleton().get_editor_settings() {
            settings.set_project_metadata(
                Self::METADATA_SECTION,
                Self::METADATA_EXPORT_PATH,
                &path.to_variant(),
            );
        }
    }

    fn resolve_initial_destination(scene: &Gd<Node3D>) -> GString {
        let scene_name = GString::from(&scene.get_name());
        let bundle_name = format!("{scene_name}.{}", Self::BUNDLE_EXTENSION);
        let remembered = Self::load_remembered_destination();
        if !remembered.is_empty() {
            return remembered.get_base_dir().path_join(&bundle_name);
        }
        let default_dir = SkExporter::output_dir(scene_name);
        if !default_dir.is_empty() {
            return GString::from(&format!("{default_dir}.{}", Self::BUNDLE_EXTENSION));
        }
        let documents = Os::singleton().get_system_dir(godot::classes::os::SystemDir::DOCUMENTS);
        documents.path_join(&bundle_name)
    }

    fn choose_destination(&mut self, scene: Gd<Node3D>, run_matgen: bool) {
        self.scene = Some(scene.clone());
        self.run_matgen = run_matgen;
        let scene_name = GString::from(&scene.get_name());
        let mut picker = FileDialog::new_alloc();
        picker.set_title(&format!("Export {scene_name} to"));
        picker.set_access(Access::FILESYSTEM);
        picker.set_file_mode(FileMode::SAVE_FILE);
        let filter = format!("*.{} ; SceneKit bundle", Self::BUNDLE_EXTENSION);
        picker.set_filters(&PackedStringArray::from(&[GString::from(&filter)][..]));
        picker.set_current_path(&Self::resolve_initial_destination(&scene));
        let this = self.to_gd();
        picker.connect(
            "file_selected",
            &Callable::from_object_method(&this, "on_destination_selected"),
        );
        picker.connect(
            "canceled",
            &Callable::from_object_method(&this, "on_picker_canceled"),
        );
        if let Some(mut parent) = self.base().get_parent() {
            parent.add_child(&picker);
        }
        picker.popup_centered_ratio_ex().ratio(0.6).done();
        self.picker = Some(picker);
    }

    fn read_engine_uptime() -> Duration {
        Duration::from_millis(Time::singleton().get_ticks_msec())
    }

    fn update_detail(&mut self, text: &str) {
        if let Some(detail) = self.detail_label.as_mut() {
            detail.set_text(text);
            detail.set_tooltip_text(text);
        }
    }

    fn update_progress(&mut self, step_num: i64, label_text: &str, percent: f64) {
        let total = self.total_steps;
        if let Some(label) = self.step_label.as_mut() {
            label.set_text(&format!("Step {step_num}/{total}  ·  {label_text}"));
        }
        if let Some(bar) = self.progress_bar.as_mut() {
            bar.set_value(percent.clamp(0.0, 100.0));
        }
    }

    fn work_dir(&self) -> GString {
        GString::from(self.plan.read_text("work_dir").as_str())
    }

    fn stop_job(&mut self) {
        let Some(job) = self.job.take() else {
            return;
        };
        job.bind().stop();
        let results = job.bind().poll().read_section("results");
        for (key, value) in results.iter_shared() {
            self.report.set(&key, &value);
        }
    }

    fn finalize_report(&mut self, is_ok: bool, is_cancelled: bool) {
        self.is_running = false;
        self.phase = ExportPhase::Done;
        self.base_mut().set_process(false);
        self.stop_job();
        if self.plan.read_flag("is_bundle_target", false) {
            SkExporter::cleanup_dir(self.work_dir());
        }
        let mut warnings = match &self.exporter {
            Some(exporter) => exporter
                .bind()
                .read_warnings()
                .try_to::<PackedStringArray>()
                .unwrap_or_else(|_| self.warnings.clone()),
            None => self.warnings.clone(),
        };
        let pack_output = self.report.read_section("pack").read_text("output");
        for warning in SkExporter::collect_pack_warnings(&pack_output, !self.audit.is_empty()) {
            warnings.push(&warning);
        }
        let is_packed = self.report.read_section("pack").read_number("code", -1.0) == 0.0;
        let bundle = if is_packed {
            self.plan.read_text("bundle_path")
        } else {
            String::new()
        };
        let elapsed = Self::read_engine_uptime().saturating_sub(self.export_started);
        self.report.set("ok", is_ok);
        self.report.set("cancelled", is_cancelled);
        self.report.set("dir", self.plan.read_text("dir"));
        self.report.set("bundle", bundle);
        self.report.set("warnings", &warnings.to_variant());
        self.report.set("audit", &self.audit);
        self.report.set("elapsed_sec", elapsed.as_secs_f64());
    }

    fn emit_finished(&mut self) {
        let report = self.report.clone();
        print_first_frame(&report);
        self.base_mut()
            .emit_signal("export_finished", &[report.to_variant()]);
    }

    fn finish_success(&mut self) {
        if let Some(bar) = self.progress_bar.as_mut() {
            bar.set_value(100.0);
        }
        self.finalize_report(true, false);
        self.emit_finished();
        let mut base = self.base_mut();
        base.hide();
        base.queue_free();
    }

    fn finish_failed(&mut self, step_label: &str, code: i64, details: &str) {
        self.finalize_report(false, false);
        self.base_mut().set_title("Export Failed");
        let text = if code >= 0 {
            format!("{step_label} failed (exit {code})")
        } else {
            step_label.to_owned()
        };
        if let Some(label) = self.step_label.as_mut() {
            label.set_text(&text);
        }
        let has_details = !details.is_empty();
        if has_details && let Some(error_box) = self.error_box.as_mut() {
            error_box.set_text(details);
            error_box.set_visible(true);
        }
        let size = if has_details {
            self.error_size()
        } else {
            self.compact_size()
        };
        let mut base = self.base_mut();
        base.set_ok_button_text("Close");
        base.popup_centered_ex().minsize(size).done();
        drop(base);
        self.emit_finished();
    }

    fn start(&mut self, scene: Gd<Node3D>, out_dir: GString, run_matgen: bool) {
        self.scene = Some(scene.clone());
        self.run_matgen = run_matgen;
        self.is_running = true;
        self.export_started = Self::read_engine_uptime();
        self.exporter = None;
        self.report = build_initial_export_report();
        self.warnings = PackedStringArray::new();
        self.audit = VarDictionary::new();
        if let Some(error_box) = self.error_box.as_mut() {
            error_box.set_visible(false);
        }
        let scene_name = GString::from(&scene.get_name());
        let mut base = self.base_mut();
        base.set_ok_button_text("Cancel");
        base.set_title(&format!("Exporting {scene_name}"));
        drop(base);
        self.plan = SkExporter::resolve_export_plan(Some(scene), out_dir, run_matgen);
        if !self.plan.read_flag("ok", false) {
            let failed_warnings = self
                .plan
                .read_value_or_nil("warnings")
                .try_to::<PackedStringArray>()
                .unwrap_or_default();
            self.warnings = failed_warnings.clone();
            let dir = self.plan.read_text("dir");
            self.update_detail(&dir);
            let joined = failed_warnings
                .as_slice()
                .iter()
                .map(GString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            self.finish_failed("Invalid export configuration", -1, &joined);
            return;
        }
        self.total_steps = if run_matgen { 6 } else { 2 };
        let dir = self.plan.read_text("dir");
        self.update_detail(&format!("Output: {dir}"));
        if let Some(detail) = self.detail_label.as_mut() {
            detail.set_tooltip_text(&dir);
        }
        self.update_progress(1, "Building scene graph...", 2.0);
        self.phase = ExportPhase::Build;
        let compact = self.compact_size();
        let mut base = self.base_mut();
        base.set_process(true);
        base.popup_centered_ex().minsize(compact).done();
    }

    pub(crate) fn open(
        mut parent: Gd<Node>,
        scene: Gd<Node3D>,
        out_dir: GString,
        run_matgen: bool,
        ui_scale: f64,
    ) -> Gd<SkExportDialog> {
        let mut dialog = SkExportDialog::new_alloc();
        dialog.bind_mut().configure(ui_scale);
        parent.add_child(&dialog);
        if out_dir.is_empty() {
            dialog.bind_mut().choose_destination(scene, run_matgen);
        } else {
            dialog.bind_mut().start(scene, out_dir, run_matgen);
        }
        dialog
    }

    fn run_build_phase(&mut self) {
        let Some(scene) = self.scene.clone().filter(Gd::is_instance_valid) else {
            self.finish_failed("Scene was freed before export completed", -1, "");
            return;
        };
        let exporter = SkExporter::new_gd();
        let content = SkScene::content_of(&scene);
        let built = exporter.bind().build_content(&scene, content, &GString::new());
        self.warnings = exporter
            .bind()
            .read_warnings()
            .try_to::<PackedStringArray>()
            .unwrap_or_default();
        self.audit = built.read_section("audit");
        let images: VarArray = built.read_section("manifest").read_list("images");
        self.image_count = images.len() as i64;
        self.image_index = 0;
        self.built = built;
        self.exporter = Some(exporter);
        DirAccess::make_dir_recursive_absolute(&self.work_dir());
        if self.image_count > 0 {
            let count = self.image_count;
            self.update_progress(2, &format!("Writing textures (0/{count})..."), 8.0);
            self.phase = ExportPhase::Images;
        } else {
            self.update_progress(2, "Writing meshes and manifest...", 20.0);
            self.phase = ExportPhase::Files;
        }
    }

    fn run_images_phase(&mut self) {
        if self.image_index < self.image_count {
            if let Some(exporter) = self.exporter.clone() {
                exporter.bind().write_image(
                    self.built.clone().upcast_any_dictionary(),
                    self.work_dir(),
                    self.image_index,
                );
            }
            self.image_index += 1;
            let fraction = self.image_index as f64 / self.image_count as f64;
            let (done, count) = (self.image_index, self.image_count);
            self.update_progress(
                2,
                &format!("Writing textures ({done}/{count})..."),
                8.0 + 14.0 * fraction,
            );
            return;
        }
        self.update_progress(2, "Writing meshes and manifest...", 22.0);
        self.phase = ExportPhase::Files;
    }

    fn run_files_phase(&mut self) {
        let work_dir = self.work_dir();
        let Some(exporter) = self.exporter.clone() else {
            return;
        };
        let written = exporter
            .bind()
            .write_manifest_and_files(self.built.clone().upcast_any_dictionary(), work_dir.clone());
        if !written {
            self.finish_failed(
                "Failed to write scene manifest or mesh files",
                -1,
                &work_dir.to_string(),
            );
            return;
        }
        if !self.run_matgen {
            self.finish_success();
            return;
        }
        let bundle_path = GString::from(self.plan.read_text("bundle_path").as_str());
        let binding_values = self.built.read_section("binding_values");
        let job = SkExportJob::start_with_bindings(&work_dir, &bundle_path, &binding_values);
        self.job = Some(job);
        self.job_step_index = -1;
        self.phase = ExportPhase::Tools;
    }

    fn run_tools_phase(&mut self) {
        let Some(job) = self.job.clone() else {
            return;
        };
        let status = job.bind().poll();
        let step_index = status.read_number("step_index", 0.0) as i64;
        let step_count = (status.read_number("step_count", 0.0) as i64).max(1);
        if step_index != self.job_step_index {
            self.job_step_index = step_index;
            self.step_started = Self::read_engine_uptime();
            self.current_step_num = 3 + step_index;
            self.current_step_label = GString::from(status.read_text("label").as_str());
        }
        let elapsed = Self::read_engine_uptime().saturating_sub(self.step_started);
        let elapsed_seconds = elapsed.as_secs_f64();
        let span = 73.0 / step_count as f64;
        let stage_start = 25.0 + step_index as f64 * span;
        let ease_progress = elapsed.div_duration_f64(Self::STEP_EASE);
        let eased = stage_start + (span - 2.0) * (1.0 - (-ease_progress).exp());
        let label = format!("{} ({elapsed_seconds:.1}s)", self.current_step_label);
        self.update_progress(self.current_step_num, &label, eased);
        if !status.read_flag("done", false) {
            return;
        }
        if status.read_flag("ok", false) {
            self.finish_success();
            return;
        }
        let failed = status.read_section("results").read_section(&status.read_text("key"));
        self.finish_failed(
            &status.read_text("label"),
            failed.read_number("code", -1.0) as i64,
            &failed.read_text("output"),
        );
    }

    fn cancel_job(&mut self, job: &Gd<SkExportJob>) {
        job.bind().cancel();
        self.phase = ExportPhase::Cancelling;
        if let Some(label) = self.step_label.as_mut() {
            label.set_text("Cancelling…");
        }
        if let Some(mut button) = self.base().get_ok_button() {
            button.set_disabled(true);
        }
    }

    fn run_cancelling_phase(&mut self) {
        let Some(job) = self.job.clone() else {
            return;
        };
        let status = job.bind().poll();
        if !status.read_flag("done", false) {
            if !self.base().is_visible() {
                let compact = self.compact_size();
                self.base_mut().popup_centered_ex().minsize(compact).done();
            }
            return;
        }
        if status.read_flag("ok", false) {
            self.finish_success();
            return;
        }
        self.cancel_export(true);
    }

    fn cancel_export(&mut self, close_window: bool) {
        self.finalize_report(false, true);
        self.emit_finished();
        if close_window {
            let mut base = self.base_mut();
            base.hide();
            base.queue_free();
        }
    }

    const STEP_EASE: Duration = Duration::from_secs(8);
    const BUNDLE_EXTENSION: &'static str = "sks";
    const METADATA_SECTION: &'static str = "scenekit";
    const METADATA_EXPORT_PATH: &'static str = "export_path";
}

#[godot_api]
impl SkExportDialog {
    #[signal]
    pub(crate) fn export_finished(report: VarDictionary);

    #[func]
    fn on_destination_selected(&mut self, path: GString) {
        if let Some(mut picker) = self.picker.take() {
            picker.queue_free();
        }
        let Some(scene) = self.scene.clone() else {
            return;
        };
        let extension = Self::BUNDLE_EXTENSION;
        let target = if path.get_extension() == extension {
            path
        } else {
            GString::from(&format!("{path}.{extension}"))
        };
        Self::remember_destination(&target);
        let run_matgen = self.run_matgen;
        let out_dir = if run_matgen {
            target
        } else {
            target.get_basename()
        };
        self.start(scene, out_dir, run_matgen);
    }

    #[func]
    fn on_picker_canceled(&mut self) {
        if let Some(mut picker) = self.picker.take() {
            picker.queue_free();
        }
        self.cancel_export(true);
    }

    #[func]
    fn on_cancel_or_close(&mut self) {
        if !self.is_running {
            let mut base = self.base_mut();
            base.hide();
            base.queue_free();
            return;
        }
        if self.phase == ExportPhase::Cancelling {
            return;
        }
        match self.job.clone() {
            Some(job) => self.cancel_job(&job),
            None => self.cancel_export(true),
        }
    }
}

#[godot_api]
impl IAcceptDialog for SkExportDialog {
    fn exit_tree(&mut self) {
        if self.is_running {
            self.cancel_export(false);
        } else {
            self.stop_job();
        }
    }

    fn process(&mut self, _delta: f64) {
        if !self.is_running {
            self.base_mut().set_process(false);
            return;
        }
        match self.phase {
            ExportPhase::Build => self.run_build_phase(),
            ExportPhase::Images => self.run_images_phase(),
            ExportPhase::Files => self.run_files_phase(),
            ExportPhase::Tools => self.run_tools_phase(),
            ExportPhase::Cancelling => self.run_cancelling_phase(),
            ExportPhase::Idle | ExportPhase::Done => self.base_mut().set_process(false),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ExportPhase {
    Idle,
    Build,
    Images,
    Files,
    Tools,
    Cancelling,
    Done,
}
