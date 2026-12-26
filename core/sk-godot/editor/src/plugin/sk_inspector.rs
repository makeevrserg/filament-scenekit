use crate::model::{BindingSync, BindingSyncTarget};
use crate::node::SkExportDialog;
use crate::usecase::RefreshAuditUseCase;
use crate::util::{
    align_editor_camera, apply_binding_syncs, build_action_button, build_audit_view,
    build_button_grid, build_category_banner, build_property_row, find_editor_color,
    find_editor_icon, read_last_audit, read_playing, scale_pixels, select_option,
    set_play_button_state, write_playing,
};
use godot::builtin::{Callable, Color, GString, VarDictionary, Variant};
use godot::classes::control::SizeFlags;
use godot::classes::text_server::AutowrapMode;
use godot::classes::{
    Button, CheckBox, Control, EditorInspectorPlugin, EditorInterface, EditorSpinSlider,
    GridContainer, HBoxContainer, HSeparator, IEditorInspectorPlugin, Label, MarginContainer,
    Node, Node3D, Object, OptionButton, VBoxContainer,
};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, NewAlloc, Singleton, WithBaseField};
use godot::register::{GodotClass, godot_api};
use sk_godot_hud::model::BindingInfo;
use sk_godot_hud::util::{
    collect_bindings, compute_number_range, read_binding_initial, read_binding_options,
    read_bool_argument, read_float_argument, read_int_argument, read_preview_value,
    reset_bindings, write_preview_value,
};
use sk_godot_manifest::util::ManifestReadExt;
use sk_godot_scene::util::is_scenekit_class;
use sk_godot_scriptvalue::util::GdExt;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

type BindingSyncs = Rc<RefCell<Vec<BindingSync>>>;

#[derive(GodotClass)]
#[class(tool, init, base = EditorInspectorPlugin, rename = SKInspector)]
pub struct SkInspector {
    base: Base<EditorInspectorPlugin>,
}

impl SkInspector {
    fn build_number_row(
        scene: &Gd<Node3D>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
    ) -> Gd<HBoxContainer> {
        let default_number = binding.object.read_property("default_number");
        let initial = read_preview_value(scene, &binding.id, default_number.clone())
            .try_to_relaxed::<f64>()
            .unwrap_or(0.0);
        let minimum = binding
            .object
            .read_property("minimum")
            .try_to_relaxed::<f64>()
            .unwrap_or(0.0);
        let maximum = binding
            .object
            .read_property("maximum")
            .try_to_relaxed::<f64>()
            .unwrap_or(0.0);
        let range = compute_number_range(minimum, maximum, &binding.id, initial);
        let mut slider = EditorSpinSlider::new_alloc();
        slider.set_min(range.slider_min);
        slider.set_max(range.slider_max);
        slider.set_step(0.001);
        slider.set_allow_greater(!range.has_range);
        slider.set_allow_lesser(!range.has_range);
        slider.set_value(initial);
        let is_updating = Rc::new(Cell::new(false));
        let (scene_ref, id) = (scene.clone(), binding.id.clone());
        let updating_flag = Rc::clone(&is_updating);
        let on_value_changed = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            if updating_flag.get() || !scene_ref.is_instance_valid() {
                return;
            }
            write_preview_value(&scene_ref, &id, read_float_argument(arguments).to_variant());
        });
        slider.clone().connect("value_changed", &on_value_changed);
        syncs.borrow_mut().push(BindingSync {
            scene: scene.clone(),
            id: binding.id.clone(),
            target: BindingSyncTarget::Number {
                default: default_number,
                slider: slider.clone(),
                is_updating,
            },
        });
        build_property_row(&binding.id, slider.upcast::<Control>())
    }

    fn build_bool_row(
        scene: &Gd<Node3D>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
    ) -> Gd<HBoxContainer> {
        let default_bool = binding.object.read_property("default_bool");
        let mut check = CheckBox::new_alloc();
        check.set_text("On");
        let initial = read_preview_value(scene, &binding.id, default_bool.clone());
        check.set_pressed(initial.booleanize());
        let (scene_ref, id) = (scene.clone(), binding.id.clone());
        let on_toggled = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            if scene_ref.is_instance_valid() {
                write_preview_value(&scene_ref, &id, read_bool_argument(arguments).to_variant());
            }
        });
        check.clone().connect("toggled", &on_toggled);
        syncs.borrow_mut().push(BindingSync {
            scene: scene.clone(),
            id: binding.id.clone(),
            target: BindingSyncTarget::Bool {
                default: default_bool,
                check: check.clone(),
            },
        });
        build_property_row(&binding.id, check.upcast::<Control>())
    }

    fn build_enum_row(
        scene: &Gd<Node3D>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
    ) -> Gd<HBoxContainer> {
        let options = read_binding_options(binding);
        let mut picker = OptionButton::new_alloc();
        picker.set_clip_text(true);
        for option in &options {
            picker.add_item(option.as_str());
        }
        picker.set_disabled(options.is_empty());
        let initial = read_binding_initial(binding);
        let current = read_preview_value(scene, &binding.id, initial.clone())
            .stringify()
            .to_string();
        select_option(&mut picker, &options, &current);
        let (scene_ref, id, choices) = (scene.clone(), binding.id.clone(), options.clone());
        let on_item_selected = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            let index = read_int_argument(arguments);
            let choice = usize::try_from(index)
                .ok()
                .and_then(|position| choices.get(position));
            let Some(choice) = choice else {
                return;
            };
            if !scene_ref.is_instance_valid() {
                return;
            }
            write_preview_value(&scene_ref, &id, GString::from(choice.as_str()).to_variant());
        });
        picker.clone().connect("item_selected", &on_item_selected);
        syncs.borrow_mut().push(BindingSync {
            scene: scene.clone(),
            id: binding.id.clone(),
            target: BindingSyncTarget::Enum {
                options,
                picker: picker.clone(),
            },
        });
        build_property_row(&binding.id, picker.upcast::<Control>())
    }

    fn build_triggers_section(scene: &Gd<Node3D>, scale: f32) -> Option<Gd<VBoxContainer>> {
        let mut grid: Option<Gd<GridContainer>> = None;
        for binding in collect_bindings(scene) {
            if binding.kind != "trigger" {
                continue;
            }
            let grid = grid.get_or_insert_with(|| build_button_grid(scale));
            let mut fire_button = build_action_button(&binding.id, "Play");
            fire_button.set_tooltip_text(&format!("Fire trigger {}", binding.id));
            let (scene_ref, id) = (scene.clone(), binding.id.clone());
            let on_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
                if !scene_ref.is_instance_valid() {
                    return;
                }
                let mut scene = scene_ref.clone();
                scene.call("fire_trigger", &[GString::from(id.as_str()).to_variant()]);
            });
            fire_button.clone().connect("pressed", &on_pressed);
            grid.add_child(&fire_button);
        }
        let grid = grid?;
        let mut section = VBoxContainer::new_alloc();
        section.add_theme_constant_override("separation", scale_pixels(4.0, scale));
        let mut title = Label::new_alloc();
        title.set_text("Triggers");
        title.add_theme_color_override(
            "font_color",
            find_editor_color("property_color").unwrap_or(Color::from_rgb(0.75, 0.75, 0.75)),
        );
        section.add_child(&title);
        section.add_child(&grid);
        Some(section)
    }

    fn build_reset_button(scene: &Gd<Node3D>, syncs: &BindingSyncs) -> Gd<Button> {
        let mut reset_button = Button::new_alloc();
        reset_button.set_text("Reset");
        reset_button.set_button_icon(find_editor_icon("Reload").as_ref());
        reset_button.set_flat(true);
        reset_button.set_tooltip_text("Reset all preview bindings to default values");
        let (scene_ref, reset_syncs) = (scene.clone(), Rc::clone(syncs));
        let on_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if !scene_ref.is_instance_valid() {
                return;
            }
            reset_bindings(&scene_ref);
            apply_binding_syncs(&reset_syncs);
        });
        reset_button.clone().connect("pressed", &on_pressed);
        reset_button
    }

    fn build_bindings_section(
        scene: &Gd<Node3D>,
        syncs: &BindingSyncs,
        scale: f32,
    ) -> Option<Gd<VBoxContainer>> {
        let mut rows: Option<Gd<VBoxContainer>> = None;
        for binding in collect_bindings(scene) {
            if binding.kind == "trigger" {
                continue;
            }
            let rows = rows.get_or_insert_with(|| {
                let mut rows = VBoxContainer::new_alloc();
                rows.add_theme_constant_override("separation", scale_pixels(4.0, scale));
                rows
            });
            match binding.kind.as_str() {
                "bool" => rows.add_child(&Self::build_bool_row(scene, &binding, syncs)),
                "enum" => rows.add_child(&Self::build_enum_row(scene, &binding, syncs)),
                _ => rows.add_child(&Self::build_number_row(scene, &binding, syncs)),
            }
        }
        let rows = rows?;
        let mut section = VBoxContainer::new_alloc();
        section.add_theme_constant_override("separation", scale_pixels(4.0, scale));
        let mut header = HBoxContainer::new_alloc();
        let mut title = Label::new_alloc();
        title.set_text("Bindings");
        title.set_h_size_flags(SizeFlags::EXPAND_FILL);
        title.add_theme_color_override(
            "font_color",
            find_editor_color("property_color").unwrap_or(Color::from_rgb(0.75, 0.75, 0.75)),
        );
        header.add_child(&title);
        header.add_child(&Self::build_reset_button(scene, syncs));
        section.add_child(&header);
        section.add_child(&rows);
        Some(section)
    }

    fn show_export_status(
        status_label: &mut Gd<Label>,
        scene: &Gd<Node3D>,
        refresh_audit: &Rc<RefreshAuditUseCase>,
        report: &VarDictionary,
    ) {
        let warnings = report
            .read_value_or_nil("warnings")
            .try_to::<godot::builtin::PackedStringArray>()
            .unwrap_or_default();
        let audit = report.read_section("audit");
        if report.read_flag("cancelled", false) {
            status_label.set_text("Export cancelled");
            status_label.add_theme_color_override(
                "font_color",
                find_editor_color("warning_color").unwrap_or(Color::from_rgb(1.0, 0.8, 0.35)),
            );
            status_label.set_visible(true);
            return;
        }
        let is_ok = report.read_flag("ok", false);
        let dir = report.read_text("dir");
        let text = if is_ok {
            let elapsed = report.read_number("elapsed_sec", 0.0);
            format!("Exported in {elapsed:.1}s -> {dir} ({} warnings)", warnings.len())
        } else {
            format!("Export failed -> {dir}")
        };
        status_label.set_text(&text);
        let color_name = if !is_ok {
            "error_color"
        } else if !warnings.is_empty() {
            "warning_color"
        } else {
            "success_color"
        };
        status_label.add_theme_color_override(
            "font_color",
            find_editor_color(color_name).unwrap_or(Color::WHITE),
        );
        status_label.set_visible(true);
        if scene.is_instance_valid() {
            refresh_audit.invoke(Some(audit));
        }
    }

    fn on_export_finished(
        report: &VarDictionary,
        export_button: &mut Gd<Button>,
        scene: &Gd<Node3D>,
        status_label: &mut Gd<Label>,
        refresh_audit: &Rc<RefreshAuditUseCase>,
    ) {
        if export_button.is_instance_valid() {
            export_button.set_disabled(false);
        }
        let is_cancelled = report.read_flag("cancelled", false);
        let audit = report.read_section("audit");
        if !is_cancelled {
            if scene.is_instance_valid() && !audit.is_empty() {
                let mut scene = scene.clone();
                scene.set("last_audit", &audit.to_variant());
            }
            let warnings = report
                .read_value_or_nil("warnings")
                .try_to::<godot::builtin::PackedStringArray>()
                .unwrap_or_default();
            for warning in warnings.as_slice() {
                godot::global::godot_warn!("SceneKit: {warning}");
            }
        }
        if status_label.is_instance_valid() {
            Self::show_export_status(status_label, scene, refresh_audit, report);
        }
    }

    fn build_export_button(
        scene: &Gd<Node3D>,
        status_label: &Gd<Label>,
        refresh_audit: &Rc<RefreshAuditUseCase>,
        scale: f32,
    ) -> Gd<Button> {
        let mut export_button = build_action_button("Export", "Save");
        export_button.set_tooltip_text("Export scene bundle asynchronously");
        let (scene_ref, status, refresh, button) = (
            scene.clone(),
            status_label.clone(),
            Rc::clone(refresh_audit),
            export_button.clone(),
        );
        let on_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if !scene_ref.is_instance_valid() {
                return;
            }
            let Some(host) = EditorInterface::singleton().get_base_control() else {
                return;
            };
            let mut disabled_button = button.clone();
            disabled_button.set_disabled(true);
            let (finish_scene, finish_status, finish_refresh, finish_button) = (
                scene_ref.clone(),
                status.clone(),
                Rc::clone(&refresh),
                button.clone(),
            );
            let dialog = SkExportDialog::open(
                host.upcast::<Node>(),
                scene_ref.clone(),
                GString::new(),
                true,
                f64::from(scale),
            );
            dialog.signals().export_finished().connect(move |report| {
                Self::on_export_finished(
                    &report,
                    &mut finish_button.clone(),
                    &finish_scene,
                    &mut finish_status.clone(),
                    &finish_refresh,
                );
            });
        });
        export_button.clone().connect("pressed", &on_pressed);
        export_button
    }

    fn build_camera_button(scene: &Gd<Node3D>) -> Gd<Button> {
        let mut camera_button = build_action_button("Align Camera", "Camera3D");
        camera_button.set_tooltip_text("Align 3D editor viewport with active camera");
        let scene_ref = scene.clone();
        let on_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            align_editor_camera(&scene_ref);
        });
        camera_button.clone().connect("pressed", &on_pressed);
        camera_button
    }

    fn build_perf_button(scene: &Gd<Node3D>, refresh_audit: &Rc<RefreshAuditUseCase>) -> Gd<Button> {
        let mut perf_button = build_action_button("Check Perf", "StatusWarning");
        perf_button.set_tooltip_text("Re-run mobile performance audit");
        let (scene_ref, refresh) = (scene.clone(), Rc::clone(refresh_audit));
        let on_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if !scene_ref.is_instance_valid() {
                return;
            }
            refresh.invoke(None);
            scene_ref.clone().call("refresh_configuration_warnings", &[]);
        });
        perf_button.clone().connect("pressed", &on_pressed);
        perf_button
    }

    fn build_action_grid(
        scene: &Gd<Node3D>,
        status_label: &Gd<Label>,
        refresh_audit: &Rc<RefreshAuditUseCase>,
        syncs: &BindingSyncs,
        scale: f32,
    ) -> Gd<GridContainer> {
        let mut grid = build_button_grid(scale);

        let mut run_button = build_action_button("Run Preview", "PlayScene");
        run_button.set_tooltip_text("Launch full runtime preview window (F6)");
        let on_run_pressed = Callable::from_fn("sk_signal_reaction", |_: &[&Variant]| {
            EditorInterface::singleton().play_current_scene();
        });
        run_button.clone().connect("pressed", &on_run_pressed);
        grid.add_child(&run_button);

        let is_playing = read_playing(scene);
        let mut play_button = build_action_button(
            if is_playing { "Pause" } else { "Play" },
            if is_playing { "Pause" } else { "Play" },
        );
        play_button.set_toggle_mode(true);
        play_button.set_pressed(is_playing);
        play_button.set_tooltip_text("Toggle in-editor preview playback");
        let (scene_ref, toggle_button) = (scene.clone(), play_button.clone());
        let on_play_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if !scene_ref.is_instance_valid() {
                return;
            }
            let next = !read_playing(&scene_ref);
            write_playing(&scene_ref, next);
            set_play_button_state(&mut toggle_button.clone(), next);
        });
        play_button.clone().connect("pressed", &on_play_pressed);
        grid.add_child(&play_button);

        let mut restart_button = build_action_button("Restart", "Reload");
        restart_button.set_tooltip_text("Reset preview simulation and bindings");
        let scene_ref = scene.clone();
        let play_ref = play_button.clone();
        let restart_syncs = Rc::clone(syncs);
        let on_restart_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if !scene_ref.is_instance_valid() {
                return;
            }
            write_playing(&scene_ref, false);
            set_play_button_state(&mut play_ref.clone(), false);
            scene_ref.clone().call("restart_preview", &[]);
            apply_binding_syncs(&restart_syncs);
        });
        restart_button.clone().connect("pressed", &on_restart_pressed);
        grid.add_child(&restart_button);

        grid.add_child(&Self::build_camera_button(scene));
        grid.add_child(&Self::build_export_button(scene, status_label, refresh_audit, scale));
        grid.add_child(&Self::build_perf_button(scene, refresh_audit));
        grid
    }

    fn build_renderer_row(scene: &Gd<Node3D>) -> Gd<HBoxContainer> {
        let choices = Self::RENDERERS.map(str::to_owned);
        let mut picker = OptionButton::new_alloc();
        for title in Self::RENDERER_TITLES {
            picker.add_item(title);
        }
        let current = scene.read_property("preview_renderer");
        select_option(&mut picker, &choices, &current.stringify().to_string());
        let scene_ref = scene.clone();
        let on_item_selected = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            let index = usize::try_from(read_int_argument(arguments)).ok();
            let choice = index.and_then(|index| choices.get(index));
            let Some(choice) = choice.filter(|_| scene_ref.is_instance_valid()) else {
                return;
            };
            let mut scene = scene_ref.clone();
            scene.set("preview_renderer", &choice.to_variant());
            EditorInterface::singleton().mark_scene_as_unsaved();
        });
        picker.clone().connect("item_selected", &on_item_selected);
        let scene_ref = scene.clone();
        let shown_picker = picker.clone();
        let on_status_changed =
            Callable::from_linked_fn("sk_signal_reaction", &picker, move |_: &[&Variant]| {
                let choices = Self::RENDERERS.map(str::to_owned);
                let current = scene_ref.read_property("preview_renderer").stringify();
                select_option(&mut shown_picker.clone(), &choices, &current.to_string());
            });
        scene
            .clone()
            .connect("renderer_status_changed", &on_status_changed);
        build_property_row("Renderer", picker.upcast::<Control>())
    }

    fn build_renderer_status(scene: &Gd<Node3D>) -> Gd<Label> {
        let status = scene.read_property("renderer_status").stringify();
        let mut label = Label::new_alloc();
        label.set_autowrap_mode(AutowrapMode::WORD_SMART);
        label.set_text(&status);
        label.set_visible(!status.is_empty());
        let shown_label = label.clone();
        let on_status_changed =
            Callable::from_linked_fn("sk_signal_reaction", &label, move |arguments: &[&Variant]| {
                let status = arguments.first().map(|status| status.stringify());
                let status = status.unwrap_or_default();
                let mut label = shown_label.clone();
                label.set_text(&status);
                label.set_visible(!status.is_empty());
            });
        scene
            .clone()
            .connect("renderer_status_changed", &on_status_changed);
        label
    }

    fn build_inspector_panel(scene: &Gd<Node3D>) -> Gd<Control> {
        let scale = EditorInterface::singleton().get_editor_scale();
        let mut margin = MarginContainer::new_alloc();
        let pad = scale_pixels(4.0, scale);
        margin.add_theme_constant_override("margin_left", pad);
        margin.add_theme_constant_override("margin_right", pad);
        margin.add_theme_constant_override("margin_top", pad);
        margin.add_theme_constant_override("margin_bottom", pad * 2);
        let mut root = VBoxContainer::new_alloc();
        root.add_theme_constant_override("separation", scale_pixels(6.0, scale));
        margin.add_child(&root);

        let syncs: BindingSyncs = Rc::default();
        let is_expanded = Rc::new(Cell::new(false));
        let mut status_label = Label::new_alloc();
        status_label.set_visible(false);
        status_label.set_autowrap_mode(AutowrapMode::WORD_SMART);
        let parts = build_audit_view(scale);
        let budget_toggle = parts.view.budget_toggle.clone();
        let budget_body = parts.budget_body;
        let view = parts.view;
        let refresh_audit = Rc::new(RefreshAuditUseCase::new(scene, view, &is_expanded));

        root.add_child(&build_category_banner("SceneKit Preview"));
        root.add_child(&Self::build_action_grid(
            scene,
            &status_label,
            &refresh_audit,
            &syncs,
            scale,
        ));
        root.add_child(&status_label);
        root.add_child(&Self::build_renderer_row(scene));
        root.add_child(&Self::build_renderer_status(scene));
        if let Some(triggers) = Self::build_triggers_section(scene, scale) {
            root.add_child(&HSeparator::new_alloc());
            root.add_child(&triggers);
        }
        if let Some(bindings) = Self::build_bindings_section(scene, &syncs, scale) {
            root.add_child(&HSeparator::new_alloc());
            root.add_child(&bindings);
        }
        root.add_child(&HSeparator::new_alloc());

        let (scene_ref, expanded, refresh, body, toggle) = (
            scene.clone(),
            Rc::clone(&is_expanded),
            Rc::clone(&refresh_audit),
            budget_body.clone(),
            budget_toggle.clone(),
        );
        let on_budget_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if !scene_ref.is_instance_valid() {
                return;
            }
            let next = !expanded.get();
            expanded.set(next);
            body.clone().set_visible(next);
            if next {
                refresh.invoke(read_last_audit(&scene_ref));
            } else {
                toggle
                    .clone()
                    .set_button_icon(find_editor_icon("GuiTreeArrowRight").as_ref());
            }
        });
        budget_toggle.clone().connect("pressed", &on_budget_pressed);
        root.add_child(&budget_toggle);
        root.add_child(&budget_body);
        refresh_audit.invoke(read_last_audit(scene));
        margin.upcast::<Control>()
    }

    const RENDERERS: [&'static str; 2] = ["godot", "filament"];
    const RENDERER_TITLES: [&'static str; 2] = ["Godot", "Filament"];
}

#[godot_api]
impl IEditorInspectorPlugin for SkInspector {
    fn can_handle(&self, object: Option<Gd<Object>>) -> bool {
        object.is_some_and(|object| is_scenekit_class(&object, "SKScene"))
    }

    fn parse_begin(&mut self, object: Option<Gd<Object>>) {
        let scene = object.and_then(|object| object.try_cast::<Node3D>().ok());
        let Some(scene) = scene else {
            return;
        };
        let panel = Self::build_inspector_panel(&scene);
        self.base_mut().add_custom_control(&panel);
    }
}
