use crate::api::HudScene;
use crate::godot::NamedScene;
use crate::model::{BindingInfo, BindingSync, BindingSyncTarget, HudPalette};
use crate::node::SkPreviewPhoneFrame;
use crate::util::{
    build_binding_label, build_card, build_circle_texture, build_hud_box, build_layers_card,
    build_number_slider, build_number_spin, build_pill_button, compute_number_range,
    read_binding_initial, read_binding_options, read_bool_argument, read_float_argument,
    read_float_property, read_int_argument,
};
use godot::builtin::{Callable, Color, GString, Side, Variant, Vector2, Vector3};
use godot::classes::box_container::AlignmentMode;
use godot::classes::control::{FocusMode, GrowDirection, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::object::ConnectFlags;
use godot::classes::scroll_container::ScrollMode;
use godot::classes::text_server::{AutowrapMode, OverrunBehavior};
use godot::classes::{
    BoxContainer, Button, CanvasLayer, CenterContainer, ColorRect, Control, Engine, HBoxContainer,
    HFlowContainer, HSlider, ICanvasLayer, ImageTexture, InputEvent, InputEventKey,
    InputEventMouseButton, InputEventMouseMotion, Label, LineEdit, Node3D, Object, OptionButton,
    PanelContainer, ScrollContainer, SpinBox, VBoxContainer,
};
use godot::global::{HorizontalAlignment, Key, MouseButton, MouseButtonMask};
use godot::meta::ToGodot;
use godot::obj::{Base, EngineBitfield, Gd, NewAlloc, Singleton, WithBaseField, WithUserSignals};
use godot::register::{GodotClass, godot_api};
use sk_godot_manifest::util::ManifestReadExt;
use sk_godot_preview::object::SkPreview;
use sk_godot_scriptvalue::util::{GdExt, resolve_duration};
use std::cell::{Cell, RefCell};
use std::ops::Mul;
use std::rc::Rc;
use std::time::Duration;

type BindingSyncs = Rc<RefCell<Vec<BindingSync>>>;

#[derive(GodotClass)]
#[class(tool, init, base = CanvasLayer, rename = SKPreviewHud)]
pub struct SkPreviewHud {
    base: Base<CanvasLayer>,
    scene: Option<Gd<Node3D>>,
    source: Option<Rc<dyn HudScene>>,
    panel: Option<Gd<PanelContainer>>,
    dock: Option<Gd<PanelContainer>>,
    dock_rows: Option<Gd<BoxContainer>>,
    status_pill: Option<Gd<PanelContainer>>,
    renderer_card: Option<Gd<PanelContainer>>,
    renderer_label: Option<Gd<Label>>,
    renderer_separator: Option<Gd<ColorRect>>,
    renderer_buttons: Vec<RendererButton>,
    play_button: Option<Gd<Button>>,
    cam_button: Option<Gd<Button>>,
    frame_button: Option<Gd<Button>>,
    controls_button: Option<Gd<Button>>,
    cam_badge: Option<Gd<Button>>,
    stats_label: Option<Gd<Label>>,
    layers_toggle: Option<Gd<Button>>,
    layers_label: Option<Gd<Label>>,
    phone_frame: Option<Gd<SkPreviewPhoneFrame>>,
    speed_separator: Option<Gd<ColorRect>>,
    speed_buttons: Vec<SpeedButton>,
    binding_syncs: BindingSyncs,
    knobs: Option<HudKnobs>,
    stats_accum: Duration,
    #[init(val = true)]
    is_phone_frame_enabled: bool,
    are_layers_expanded: bool,
    orbit_target: Vector3,
    #[init(val = 5.0)]
    orbit_distance: f64,
    orbit_yaw: f64,
    orbit_pitch: f64,
    press_origin: Vector2,
    is_orbit_pending: bool,
    is_orbit_dragging: bool,
    is_pan_dragging: bool,
}

impl SkPreviewHud {
    fn find_preview(&self) -> Option<Gd<SkPreview>> {
        self.source.as_ref()?.preview()
    }

    fn is_scene_playing(&self) -> bool {
        self.source.as_ref().is_some_and(|source| source.is_playing())
    }

    fn has_renderer(&self) -> bool {
        self.source.as_ref().is_some_and(|source| !source.renderer().is_empty())
    }

    fn play_text(is_playing: bool) -> &'static str {
        if is_playing { "⏸  Pause" } else { "▶  Play" }
    }

    fn build_phone_frame(&mut self) {
        let mut frame = SkPreviewPhoneFrame::new_alloc();
        frame.set_anchors_preset(LayoutPreset::FULL_RECT);
        frame.set_mouse_filter(MouseFilter::IGNORE);
        frame.set_visible(self.is_phone_frame_enabled);
        self.base_mut().add_child(&frame);
        self.phone_frame = Some(frame);
    }

    fn callable_for(&self, method: &str) -> Callable {
        Callable::from_object_method(&self.to_gd(), method)
    }

    fn build_status_pill(&mut self, scene_name: &str) -> Gd<PanelContainer> {
        let mut pill = PanelContainer::new_alloc();
        pill.set_mouse_filter(MouseFilter::STOP);
        pill.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
        pill.add_theme_stylebox_override(
            "panel",
            &build_hud_box(HudPalette::GLASS, HudPalette::GLASS_BORDER, 18, 12.0, 6.0),
        );
        let mut row = HBoxContainer::new_alloc();
        row.add_theme_constant_override("separation", 10);
        let mut title = Label::new_alloc();
        title.set_text(scene_name);
        title.add_theme_font_size_override("font_size", 13);
        title.add_theme_color_override("font_color", HudPalette::TEXT);
        row.add_child(&title);
        let mut separator = ColorRect::new_alloc();
        separator.set_color(HudPalette::GLASS_BORDER);
        separator.set_custom_minimum_size(Vector2::new(1.0, 14.0));
        separator.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        row.add_child(&separator);
        let mut stats = Label::new_alloc();
        stats.set_text("0 FPS");
        stats.add_theme_font_size_override("font_size", 12);
        stats.add_theme_color_override("font_color", HudPalette::MUTED);
        row.add_child(&stats);
        let mut badge = build_pill_button("Scene Cam", false);
        badge.add_theme_font_size_override("font_size", 11);
        badge.connect("pressed", &self.callable_for("on_toggle_camera_mode"));
        row.add_child(&badge);
        pill.add_child(&row);
        self.status_pill = Some(pill.clone());
        self.stats_label = Some(stats);
        self.cam_badge = Some(badge);
        pill
    }

    fn build_renderer_card(&mut self) -> Gd<PanelContainer> {
        let mut card = PanelContainer::new_alloc();
        card.set_visible(false);
        card.set_mouse_filter(MouseFilter::STOP);
        card.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
        card.add_theme_stylebox_override(
            "panel",
            &build_hud_box(HudPalette::GLASS, HudPalette::GLASS_BORDER, 14, Self::CARD_PAD_X, 8.0),
        );
        let mut label = Label::new_alloc();
        label.set_mouse_filter(MouseFilter::IGNORE);
        label.set_autowrap_mode(AutowrapMode::WORD_SMART);
        label.set_max_lines_visible(Self::STATUS_LINES);
        label.set_text_overrun_behavior(OverrunBehavior::TRIM_ELLIPSIS);
        label.add_theme_font_size_override("font_size", Self::STATUS_FONT_SIZE);
        label.add_theme_color_override("font_color", HudPalette::TEXT);
        card.add_child(&label);
        card.connect_flags(
            "item_rect_changed",
            &self.callable_for("on_viewport_resized"),
            ConnectFlags::DEFERRED,
        );
        self.renderer_card = Some(card.clone());
        self.renderer_label = Some(label);
        card
    }

    fn build_status_column(&mut self, scene_name: &str) {
        let mut column = VBoxContainer::new_alloc();
        column.set_mouse_filter(MouseFilter::IGNORE);
        column.set_anchor(Side::BOTTOM, 1.0);
        column.set_offset(Side::LEFT, 14.0);
        column.set_offset(Side::TOP, 14.0);
        column.set_offset(Side::BOTTOM, -14.0);
        column.add_theme_constant_override("separation", 10);
        column.add_child(&self.build_status_pill(scene_name));
        column.add_child(&self.build_renderer_card());
        self.base_mut().add_child(&column);
    }

    fn build_vertical_separator() -> Gd<ColorRect> {
        let mut separator = ColorRect::new_alloc();
        separator.set_color(HudPalette::GLASS_BORDER);
        separator.set_custom_minimum_size(Vector2::new(1.0, 20.0));
        separator.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        separator
    }

    fn build_renderer_row(&mut self) -> Gd<HBoxContainer> {
        let mut row = HBoxContainer::new_alloc();
        row.set_alignment(AlignmentMode::CENTER);
        row.add_theme_constant_override("separation", 6);
        let mut title = Label::new_alloc();
        title.set_text("Renderer");
        title.add_theme_font_size_override("font_size", 12);
        title.add_theme_color_override("font_color", HudPalette::MUTED);
        row.add_child(&title);
        for (renderer, label) in Self::RENDERERS.into_iter().zip(Self::RENDERER_TITLES) {
            let mut button = build_pill_button(label, false);
            button.set_toggle_mode(true);
            button.set_tooltip_text(&format!("Draw the preview with {label} (G switches)"));
            let callable = self.callable_for("on_set_renderer").bind(&[renderer.to_variant()]);
            button.connect("pressed", &callable);
            row.add_child(&button);
            self.renderer_buttons.push(RendererButton { renderer, button });
        }
        row
    }

    fn build_playback_row(&mut self) -> Gd<HBoxContainer> {
        let mut row = HBoxContainer::new_alloc();
        row.set_alignment(AlignmentMode::CENTER);
        row.add_theme_constant_override("separation", 6);
        let mut play = build_pill_button("⏸  Pause", true);
        play.set_custom_minimum_size(Vector2::new(88.0, 0.0));
        play.set_tooltip_text("Play / Pause (Space)");
        play.connect("pressed", &self.callable_for("on_toggle_play"));
        row.add_child(&play);
        self.play_button = Some(play);
        let mut restart = build_pill_button("↺", false);
        restart.set_custom_minimum_size(Vector2::new(34.0, 0.0));
        restart.set_tooltip_text("Restart scene (R)");
        restart.connect("pressed", &self.callable_for("on_restart_scene"));
        row.add_child(&restart);
        let separator = Self::build_vertical_separator();
        row.add_child(&separator);
        self.speed_separator = Some(separator);
        for preset in Self::SPEED_PRESETS {
            let label = format!("{}x", preset.to_variant().stringify());
            let mut button = build_pill_button(&label, false);
            button.set_toggle_mode(true);
            button.set_tooltip_text(&format!("Playback speed {label}"));
            let callable = self.callable_for("on_set_speed").bind(&[preset.to_variant()]);
            button.connect("pressed", &callable);
            row.add_child(&button);
            self.speed_buttons.push(SpeedButton { preset, button });
        }
        row.add_child(&Self::build_vertical_separator());
        let mut camera = build_pill_button("Scene Cam", false);
        camera.set_tooltip_text("Toggle Scene Cam / Free Orbit Cam (C)");
        camera.connect("pressed", &self.callable_for("on_toggle_camera_mode"));
        row.add_child(&camera);
        self.cam_button = Some(camera);
        let mut frame = build_pill_button("Phone", false);
        frame.set_toggle_mode(true);
        frame.set_tooltip_text("Toggle 9:19.5 phone frame (F)");
        frame.connect("pressed", &self.callable_for("on_toggle_phone_frame"));
        row.add_child(&frame);
        self.frame_button = Some(frame);
        let mut controls = build_pill_button("Controls", false);
        controls.set_toggle_mode(true);
        controls.set_pressed(true);
        controls.set_tooltip_text("Show / Hide Controls (H / Tab)");
        controls.connect("pressed", &self.callable_for("on_toggle_panel"));
        row.add_child(&controls);
        self.controls_button = Some(controls);
        row
    }

    fn build_dock(&mut self) {
        let mut holder = CenterContainer::new_alloc();
        holder.set_mouse_filter(MouseFilter::IGNORE);
        holder.set_anchor(Side::LEFT, 0.0);
        holder.set_anchor(Side::RIGHT, 1.0);
        holder.set_anchor(Side::TOP, 1.0);
        holder.set_anchor(Side::BOTTOM, 1.0);
        holder.set_offset(Side::TOP, -62.0);
        holder.set_offset(Side::BOTTOM, -14.0);
        holder.set_v_grow_direction(GrowDirection::BEGIN);
        let mut dock = PanelContainer::new_alloc();
        dock.set_mouse_filter(MouseFilter::STOP);
        dock.add_theme_stylebox_override(
            "panel",
            &build_hud_box(HudPalette::GLASS, HudPalette::GLASS_BORDER, 22, 10.0, 6.0),
        );
        let mut rows = BoxContainer::new_alloc();
        rows.add_theme_constant_override("separation", 6);
        rows.add_child(&self.build_playback_row());
        if self.has_renderer() {
            let separator = Self::build_vertical_separator();
            rows.add_child(&separator);
            rows.add_child(&self.build_renderer_row());
            self.renderer_separator = Some(separator);
        }
        dock.add_child(&rows);
        holder.add_child(&dock);
        self.base_mut().add_child(&holder);
        self.dock = Some(dock);
        self.dock_rows = Some(rows);
    }

    fn link_scene_methods(&self, scene: &Gd<Node3D>) {
        let mut hud = self.to_gd().upcast::<Object>();
        hud.connect(
            "preview_value_changed",
            &Callable::from_object_method(scene, "set_preview_value"),
        );
        hud.connect("trigger_fired", &Callable::from_object_method(scene, "fire_trigger"));
        hud.connect(
            "restart_requested",
            &Callable::from_object_method(scene, "restart_preview"),
        );
        hud.connect("playing_changed", &Callable::from_object_method(scene, "set_playing"));
        hud.connect("speed_changed", &Callable::from_object_method(scene, "set_preview_speed"));
    }

    fn link_scene_renderer(&self, scene: &Gd<Node3D>) {
        self.to_gd().upcast::<Object>().connect(
            "renderer_changed",
            &Callable::from_object_method(scene, "set_preview_renderer"),
        );
        scene.clone().connect(
            "renderer_status_changed",
            &self.callable_for("on_renderer_status_changed"),
        );
    }

    fn emit_preview_value(hud: &Gd<Self>, id: &str, value: &Variant) {
        hud.signals()
            .preview_value_changed()
            .emit(&GString::from(id), value);
    }

    fn emit_bindings_reset(hud: &Gd<Self>, source: &dyn HudScene) {
        for binding in source.bindings() {
            if binding.kind == "trigger" {
                continue;
            }
            Self::emit_preview_value(hud, &binding.id, &read_binding_initial(&binding));
        }
    }

    fn select_current_option(
        picker: &mut Gd<OptionButton>,
        source: &dyn HudScene,
        binding: &BindingInfo,
        options: &[String],
    ) {
        let initial = read_binding_initial(binding);
        let current = source.preview_value(&binding.id, initial)
            .stringify()
            .to_string();
        if let Some(index) = options.iter().position(|option| *option == current) {
            picker.select(index as i32);
        }
    }

    fn apply_binding_sync(sync: &BindingSync) {
        match &sync.target {
            BindingSyncTarget::Number {
                default,
                spin,
                slider,
                is_updating,
            } => {
                let current = sync.source.preview_value(&sync.id, default.clone())
                    .try_to_relaxed::<f64>()
                    .unwrap_or(0.0);
                let (mut spin, mut slider) = (spin.clone(), slider.clone());
                is_updating.set(true);
                spin.set_value(current);
                let (minimum, maximum) = (slider.get_min(), slider.get_max());
                slider.set_value(current.clamp(minimum, maximum));
                is_updating.set(false);
            }
            BindingSyncTarget::Bool { default, toggle } => {
                let current = sync.source.preview_value(&sync.id, default.clone()).booleanize();
                let mut toggle = toggle.clone();
                toggle.set_pressed_no_signal(current);
                toggle.set_text(if current { "ON" } else { "OFF" });
            }
            BindingSyncTarget::Enum {
                binding,
                options,
                picker,
            } => {
                let mut picker = picker.clone();
                Self::select_current_option(&mut picker, sync.source.as_ref(), binding, options);
            }
        }
    }

    fn apply_binding_syncs(syncs: &BindingSyncs) {
        for sync in syncs.borrow().iter() {
            Self::apply_binding_sync(sync);
        }
    }

    fn link_number_controls(
        source: &Rc<dyn HudScene>,
        hud: &Gd<Self>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
        spin: &Gd<SpinBox>,
        slider: &Gd<HSlider>,
        default_number: Variant,
    ) {
        let is_updating = Rc::new(Cell::new(false));
        let (hud_ref, id, flag, linked_spin) = (
            hud.clone(),
            binding.id.clone(),
            Rc::clone(&is_updating),
            spin.clone(),
        );
        let on_slider_changed = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            if flag.get() {
                return;
            }
            let value = read_float_argument(arguments);
            flag.set(true);
            linked_spin.clone().set_value(value);
            Self::emit_preview_value(&hud_ref, &id, &value.to_variant());
            flag.set(false);
        });
        slider.clone().connect("value_changed", &on_slider_changed);
        let (hud_ref, id, flag, linked_slider) = (
            hud.clone(),
            binding.id.clone(),
            Rc::clone(&is_updating),
            slider.clone(),
        );
        let on_spin_changed = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            if flag.get() {
                return;
            }
            let value = read_float_argument(arguments);
            flag.set(true);
            let mut slider = linked_slider.clone();
            let (minimum, maximum) = (slider.get_min(), slider.get_max());
            slider.set_value(value.clamp(minimum, maximum));
            Self::emit_preview_value(&hud_ref, &id, &value.to_variant());
            flag.set(false);
        });
        spin.clone().connect("value_changed", &on_spin_changed);
        syncs.borrow_mut().push(BindingSync {
            source: Rc::clone(source),
            id: binding.id.clone(),
            target: BindingSyncTarget::Number {
                default: default_number,
                spin: spin.clone(),
                slider: slider.clone(),
                is_updating,
            },
        });
    }

    fn build_number_row(
        source: &Rc<dyn HudScene>,
        hud: &Gd<Self>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
        knobs: &HudKnobs,
    ) -> Gd<VBoxContainer> {
        let mut wrapper = VBoxContainer::new_alloc();
        wrapper.add_theme_constant_override("separation", 4);
        let mut top = HBoxContainer::new_alloc();
        top.add_child(&build_binding_label(&binding.id));
        let default_number = binding.object.read_property("default_number");
        let initial = source.preview_value(&binding.id, default_number.clone())
            .try_to_relaxed::<f64>()
            .unwrap_or(0.0);
        let range = compute_number_range(
            read_float_property(binding, "minimum"),
            read_float_property(binding, "maximum"),
            &binding.id,
            initial,
        );
        let spin = build_number_spin(&range, initial);
        top.add_child(&spin);
        wrapper.add_child(&top);

        let slider = build_number_slider(&range, initial, knobs);
        wrapper.add_child(&slider);

        Self::link_number_controls(source, hud, binding, syncs, &spin, &slider, default_number);
        wrapper
    }

    fn build_bool_row(
        source: &Rc<dyn HudScene>,
        hud: &Gd<Self>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
    ) -> Gd<HBoxContainer> {
        let mut row = HBoxContainer::new_alloc();
        row.add_child(&build_binding_label(&binding.id));
        let default_bool = binding.object.read_property("default_bool");
        let initial = source.preview_value(&binding.id, default_bool.clone()).booleanize();
        let mut toggle = build_pill_button(if initial { "ON" } else { "OFF" }, false);
        toggle.set_toggle_mode(true);
        toggle.set_pressed(initial);
        toggle.set_custom_minimum_size(Vector2::new(54.0, 0.0));
        let (hud_ref, id, label_button) = (hud.clone(), binding.id.clone(), toggle.clone());
        let on_toggled = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            let is_on = read_bool_argument(arguments);
            label_button.clone().set_text(if is_on { "ON" } else { "OFF" });
            Self::emit_preview_value(&hud_ref, &id, &is_on.to_variant());
        });
        toggle.connect("toggled", &on_toggled);
        row.add_child(&toggle);
        syncs.borrow_mut().push(BindingSync {
            source: Rc::clone(source),
            id: binding.id.clone(),
            target: BindingSyncTarget::Bool {
                default: default_bool,
                toggle,
            },
        });
        row
    }

    fn build_enum_row(
        source: &Rc<dyn HudScene>,
        hud: &Gd<Self>,
        binding: &BindingInfo,
        syncs: &BindingSyncs,
    ) -> Gd<HBoxContainer> {
        let mut row = HBoxContainer::new_alloc();
        row.add_child(&build_binding_label(&binding.id));
        let options = read_binding_options(binding);
        let mut picker = OptionButton::new_alloc();
        picker.set_focus_mode(FocusMode::NONE);
        picker.add_theme_font_size_override("font_size", 12);
        picker.add_theme_color_override("font_color", HudPalette::TEXT);
        picker.add_theme_stylebox_override(
            "normal",
            &build_hud_box(HudPalette::BUTTON, HudPalette::CARD_BORDER, 7, 10.0, 4.0),
        );
        picker.add_theme_stylebox_override(
            "hover",
            &build_hud_box(HudPalette::BUTTON_HOVER, HudPalette::GLASS_BORDER, 7, 10.0, 4.0),
        );
        picker.add_theme_stylebox_override(
            "pressed",
            &build_hud_box(HudPalette::BUTTON_PRESSED, HudPalette::ACCENT, 7, 10.0, 4.0),
        );
        for option in &options {
            picker.add_item(option.as_str());
        }
        Self::select_current_option(&mut picker, source.as_ref(), binding, &options);
        let (hud_ref, id, choices) = (hud.clone(), binding.id.clone(), options.clone());
        let on_item_selected = Callable::from_fn("sk_signal_reaction", move |arguments: &[&Variant]| {
            let choice = usize::try_from(read_int_argument(arguments))
                .ok()
                .and_then(|position| choices.get(position));
            if let Some(choice) = choice {
                Self::emit_preview_value(&hud_ref, &id, &GString::from(choice.as_str()).to_variant());
            }
        });
        picker.connect("item_selected", &on_item_selected);
        row.add_child(&picker);
        syncs.borrow_mut().push(BindingSync {
            source: Rc::clone(source),
            id: binding.id.clone(),
            target: BindingSyncTarget::Enum {
                binding: binding.clone(),
                options,
                picker,
            },
        });
        row
    }

    fn build_reset_button(
        source: &Rc<dyn HudScene>,
        hud: &Gd<Self>,
        syncs: &BindingSyncs,
    ) -> Gd<Button> {
        let mut reset_button = Button::new_alloc();
        reset_button.set_text("Reset");
        reset_button.set_flat(true);
        reset_button.set_focus_mode(FocusMode::NONE);
        reset_button.add_theme_font_size_override("font_size", 11);
        reset_button.add_theme_color_override("font_color", HudPalette::ACCENT);
        reset_button.add_theme_color_override("font_hover_color", HudPalette::ACCENT_HOVER);
        let (scene_ref, hud_ref, reset_syncs) = (Rc::clone(source), hud.clone(), Rc::clone(syncs));
        let on_reset = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            Self::emit_bindings_reset(&hud_ref, scene_ref.as_ref());
            Self::apply_binding_syncs(&reset_syncs);
        });
        reset_button.connect("pressed", &on_reset);
        reset_button
    }

    fn build_trigger_button(hud: &Gd<Self>, binding: &BindingInfo) -> Gd<Button> {
        let mut fire_button = build_pill_button(&format!("▶  {}", binding.id), false);
        let soft = build_hud_box(HudPalette::ACCENT_SOFT, HudPalette::ACCENT, 8, 10.0, 5.0);
        let hover = build_hud_box(HudPalette::ACCENT, HudPalette::ACCENT_HOVER, 8, 10.0, 5.0);
        let pressed = build_hud_box(HudPalette::ACCENT, Color::WHITE, 8, 10.0, 5.0);
        fire_button.add_theme_stylebox_override("normal", &soft);
        fire_button.add_theme_stylebox_override("hover", &hover);
        fire_button.add_theme_stylebox_override("pressed", &pressed);
        let (hud_ref, id) = (hud.clone(), binding.id.clone());
        let on_fired = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            hud_ref.signals().trigger_fired().emit(&GString::from(id.as_str()));
        });
        fire_button.connect("pressed", &on_fired);
        fire_button
    }

    fn build_bindings_cards(
        source: &Rc<dyn HudScene>,
        hud: &Gd<Self>,
        syncs: &BindingSyncs,
        knobs: &HudKnobs,
    ) -> Vec<Gd<Control>> {
        let mut triggers: Option<Gd<HFlowContainer>> = None;
        let mut rows: Option<Gd<VBoxContainer>> = None;
        for binding in source.bindings() {
            if binding.kind == "trigger" {
                let flow = triggers.get_or_insert_with(|| {
                    let mut flow = HFlowContainer::new_alloc();
                    flow.add_theme_constant_override("h_separation", 6);
                    flow.add_theme_constant_override("v_separation", 6);
                    flow
                });
                flow.add_child(&Self::build_trigger_button(hud, &binding));
                continue;
            }
            let rows = rows.get_or_insert_with(|| {
                let mut rows = VBoxContainer::new_alloc();
                rows.add_theme_constant_override("separation", 10);
                rows
            });
            match binding.kind.as_str() {
                "bool" => rows.add_child(&Self::build_bool_row(source, hud, &binding, syncs)),
                "enum" => rows.add_child(&Self::build_enum_row(source, hud, &binding, syncs)),
                _ => rows.add_child(&Self::build_number_row(source, hud, &binding, syncs, knobs)),
            }
        }
        let mut cards = Vec::new();
        if let Some(triggers) = triggers {
            let mut section = build_card("TRIGGERS");
            section.content.add_child(&triggers);
            cards.push(section.card.upcast::<Control>());
        }
        if let Some(rows) = rows {
            let mut section = build_card("BINDINGS");
            section.header.add_child(&Self::build_reset_button(source, hud, syncs));
            section.content.add_child(&rows);
            cards.push(section.card.upcast::<Control>());
        }
        cards
    }

    fn build_layers_section(&mut self, content: &mut Gd<VBoxContainer>) {
        let layers = build_layers_card();
        layers.toggle.clone().connect("pressed", &self.callable_for("on_toggle_layers"));
        content.add_child(&layers.card);
        self.layers_toggle = Some(layers.toggle);
        self.layers_label = Some(layers.label);
    }

    fn build_key_hint(&self) -> Gd<Label> {
        let renderer = if self.has_renderer() { " · G Renderer" } else { "" };
        let text = format!("Space Play · R Reset{renderer} · Drag Orbit · Scroll Zoom · H Hide");
        let mut hint = Label::new_alloc();
        hint.set_text(&text);
        hint.set_horizontal_alignment(HorizontalAlignment::CENTER);
        hint.set_autowrap_mode(AutowrapMode::WORD_SMART);
        hint.add_theme_font_size_override("font_size", 10);
        hint.add_theme_color_override("font_color", HudPalette::MUTED);
        hint
    }

    fn build_panel(&mut self) {
        let mut panel = PanelContainer::new_alloc();
        panel.set_mouse_filter(MouseFilter::STOP);
        panel.set_anchor(Side::LEFT, 1.0);
        panel.set_anchor(Side::RIGHT, 1.0);
        panel.set_anchor(Side::TOP, 0.0);
        panel.set_anchor(Side::BOTTOM, 1.0);
        panel.set_offset(Side::LEFT, -(Self::PANEL_WIDTH + 14.0));
        panel.set_offset(Side::RIGHT, -14.0);
        panel.set_offset(Side::TOP, 14.0);
        panel.set_offset(Side::BOTTOM, -74.0);
        panel.add_theme_stylebox_override(
            "panel",
            &build_hud_box(HudPalette::GLASS, HudPalette::GLASS_BORDER, 14, 12.0, 12.0),
        );
        let mut root_column = VBoxContainer::new_alloc();
        root_column.add_theme_constant_override("separation", 10);
        panel.add_child(&root_column);
        let mut scroll = ScrollContainer::new_alloc();
        scroll.set_v_size_flags(SizeFlags::EXPAND_FILL);
        scroll.set_h_size_flags(SizeFlags::EXPAND_FILL);
        scroll.set_horizontal_scroll_mode(ScrollMode::DISABLED);
        root_column.add_child(&scroll);
        let mut content = VBoxContainer::new_alloc();
        content.set_h_size_flags(SizeFlags::EXPAND_FILL);
        content.add_theme_constant_override("separation", 10);
        scroll.add_child(&content);
        if let Some(source) = self.source.clone() {
            let knobs = self.knobs.clone().unwrap_or(HudKnobs {
                knob: None,
                knob_highlight: None,
            });
            let hud = self.to_gd();
            for card in Self::build_bindings_cards(&source, &hud, &self.binding_syncs, &knobs) {
                content.add_child(&card);
            }
        }
        self.build_layers_section(&mut content);
        root_column.add_child(&self.build_key_hint());
        self.base_mut().add_child(&panel);
        self.panel = Some(panel);
    }

    fn refresh_layers(&mut self) {
        let Some(scene) = self.scene.clone().filter(Gd::is_instance_valid) else {
            return;
        };
        let _ = scene;
        let states = self
            .find_preview()
            .filter(|preview| preview.bind().read_is_ready())
            .map(|preview| preview.bind().layer_states())
            .unwrap_or_default();
        let is_expanded = self.are_layers_expanded;
        if let Some(toggle) = self.layers_toggle.as_mut() {
            let arrow = if is_expanded { "▾" } else { "▸" };
            toggle.set_text(&format!("{arrow}  State Machine ({})", states.len()));
        }
        if !is_expanded {
            return;
        }
        let Some(label) = self.layers_label.as_mut() else {
            return;
        };
        if states.is_empty() {
            label.set_text("No layers");
            return;
        }
        let mut keys: Vec<String> = states
            .iter_shared()
            .map(|(key, _)| key.stringify().to_string())
            .collect();
        keys.sort();
        let lines: Vec<String> = keys
            .iter()
            .map(|key| {
                let value = states.read_text(key);
                format!("{key}  →  {value}")
            })
            .collect();
        label.set_text(&lines.join("\n"));
    }

    fn update_camera_labels(&mut self, is_free: bool) {
        let text = if is_free { "Free Cam" } else { "Scene Cam" };
        for button in [self.cam_button.as_mut(), self.cam_badge.as_mut()]
            .into_iter()
            .flatten()
        {
            button.set_text(text);
        }
    }

    fn mark_speed_buttons(&mut self, value: f64) {
        for speed_button in &mut self.speed_buttons {
            let delta = speed_button.preset - value;
            speed_button.button.set_pressed_no_signal(delta.abs() < 1e-5);
        }
    }

    fn mark_renderer_buttons(&mut self, renderer: &str) {
        for renderer_button in &mut self.renderer_buttons {
            let is_current = renderer_button.renderer == renderer;
            renderer_button.button.set_pressed_no_signal(is_current);
        }
    }

    fn fit_renderer_status(&mut self, viewport_width: f32) {
        let Some(label) = self.renderer_label.as_mut() else {
            return;
        };
        let Some(font) = label.get_theme_font("font") else {
            return;
        };
        let text = label.get_text();
        let needed = font
            .get_multiline_string_size_ex(&text)
            .font_size(Self::STATUS_FONT_SIZE)
            .done()
            .x
            .ceil();
        let usable = viewport_width - 28.0 - Self::CARD_PAD_X * 2.0;
        let limit = Self::STATUS_WIDTH.min(usable.max(120.0));
        label.set_custom_minimum_size(Vector2::new(needed.min(limit), 0.0));
    }

    fn compute_tight_panel_top(&self) -> f32 {
        let card = self.renderer_card.as_ref().filter(|card| card.is_visible());
        card.map_or(58.0, |card| card.get_global_rect().end().y + 10.0)
    }

    fn layout_for_viewport(&mut self) {
        let Some(viewport) = self.base().get_viewport() else {
            return;
        };
        let size = viewport.get_visible_rect().size;
        self.fit_renderer_status(size.x);
        let tight_top = self.compute_tight_panel_top();
        let is_stacked = size.x < Self::WIDE_DOCK_WIDTH;
        let has_second_row = is_stacked && self.has_renderer();
        if let Some(rows) = self.dock_rows.as_mut() {
            rows.set_vertical(is_stacked);
        }
        if let Some(separator) = self.renderer_separator.as_mut() {
            separator.set_visible(!is_stacked);
        }
        if let Some(panel) = self.panel.as_mut() {
            let is_tight = size.x < 760.0;
            let width = if is_tight {
                let usable = size.x - 28.0;
                Self::PANEL_WIDTH.min(usable.max(180.0))
            } else {
                Self::PANEL_WIDTH
            };
            panel.set_offset(Side::LEFT, -(width + 14.0));
            panel.set_offset(Side::TOP, if is_tight { tight_top } else { 14.0 });
            panel.set_offset(Side::BOTTOM, if has_second_row { -112.0 } else { -74.0 });
        }
        let show_speeds = size.x >= 640.0;
        if let Some(separator) = self.speed_separator.as_mut() {
            separator.set_visible(show_speeds);
        }
        for speed_button in &mut self.speed_buttons {
            speed_button.button.set_visible(show_speeds);
        }
    }

    fn show_renderer_status(&mut self, status: &str) {
        if let Some(label) = self.renderer_label.as_mut() {
            label.set_text(status);
        }
        if let Some(card) = self.renderer_card.as_mut() {
            card.set_tooltip_text(status);
            card.set_visible(!status.is_empty());
        }
        self.layout_for_viewport();
    }

    fn sync_controls(&mut self) {
        let is_playing = self.is_scene_playing();
        if let Some(button) = self.play_button.as_mut() {
            button.set_text(Self::play_text(is_playing));
        }
        let is_free = self
            .find_preview()
            .is_some_and(|preview| preview.bind().read_free_camera());
        self.update_camera_labels(is_free);
        let frame_enabled = self.is_phone_frame_enabled;
        if let Some(button) = self.frame_button.as_mut() {
            button.set_pressed_no_signal(frame_enabled);
        }
        let panel_visible = self.panel.as_ref().is_some_and(|panel| panel.is_visible());
        if let Some(button) = self.controls_button.as_mut() {
            button.set_pressed_no_signal(panel_visible);
        }
        let speed = self.source.as_ref().map_or(1.0, |source| source.speed());
        self.mark_speed_buttons(speed);
        if let Some(source) = self.source.clone() {
            self.mark_renderer_buttons(&source.renderer());
            self.show_renderer_status(&source.renderer_status());
        }
        Self::apply_binding_syncs(&self.binding_syncs);
    }

    fn is_over_ui(&self, position: Vector2) -> bool {
        let controls = [
            self.panel.clone().map(Gd::upcast::<Control>),
            self.dock.clone().map(Gd::upcast::<Control>),
            self.status_pill.clone().map(Gd::upcast::<Control>),
            self.renderer_card.clone().map(Gd::upcast::<Control>),
        ];
        controls
            .into_iter()
            .flatten()
            .any(|control| control.is_visible() && control.get_global_rect().contains_point(position))
    }

    fn seed_orbit_from_scene_camera(&mut self) {
        let Some(preview) = self.find_preview() else {
            return;
        };
        let camera = preview.bind().active_camera();
        let transform = match camera.filter(|camera| camera.is_inside_tree()) {
            Some(camera) => camera.get_global_transform(),
            None => preview.bind().scene_camera_transform(),
        };
        let position = transform.origin;
        let forward = -transform.basis.col_c().normalized();
        let distance_to_origin = f64::from(forward.dot(-position));
        self.orbit_distance = if distance_to_origin > 0.25 {
            distance_to_origin
        } else {
            f64::from(position.length()).max(0.25)
        };
        self.orbit_target = position + forward * self.orbit_distance as f32;
        let offset = position - self.orbit_target;
        if offset.length_squared() > 1e-6 {
            let direction = offset / offset.length();
            self.orbit_pitch = f64::from(direction.y).clamp(-1.0, 1.0).asin().clamp(-1.5, 1.5);
            self.orbit_yaw = f64::from(direction.x).atan2(f64::from(direction.z));
        }
    }

    fn apply_free_camera(&mut self) {
        let Some(preview) = self.find_preview() else {
            return;
        };
        let Some(mut camera) = preview.bind().active_camera() else {
            return;
        };
        let cos_pitch = self.orbit_pitch.cos();
        let offset = Vector3::new(
            (self.orbit_yaw.sin() * cos_pitch) as f32,
            self.orbit_pitch.sin() as f32,
            (self.orbit_yaw.cos() * cos_pitch) as f32,
        ) * self.orbit_distance as f32;
        camera
            .look_at_from_position_ex(self.orbit_target + offset, self.orbit_target)
            .up(Vector3::UP)
            .done();
    }

    fn enter_free_camera(&mut self) {
        let Some(preview) = self.find_preview() else {
            return;
        };
        if preview.bind().read_free_camera() {
            return;
        }
        self.seed_orbit_from_scene_camera();
        preview.bind().replace_free_camera(true);
        self.update_camera_labels(true);
    }

    fn set_panel_visible(&mut self, is_visible: bool) {
        if let Some(panel) = self.panel.as_mut() {
            panel.set_visible(is_visible);
        }
        if let Some(button) = self.controls_button.as_mut() {
            button.set_pressed_no_signal(is_visible);
        }
    }

    fn mark_input_handled(&self) {
        if let Some(mut viewport) = self.base().get_viewport() {
            viewport.set_input_as_handled();
        }
    }

    fn switch_renderer(&mut self) {
        let current = self.source.as_ref().map(|source| source.renderer()).unwrap_or_default();
        let next = Self::RENDERERS.into_iter().find(|renderer| *renderer != current);
        if let Some(next) = next {
            self.on_set_renderer(GString::from(next));
        }
    }

    fn react_to_key(&mut self, key_event: &Gd<InputEventKey>) {
        if !key_event.is_pressed() || key_event.is_echo() {
            return;
        }
        if key_event.is_ctrl_pressed() || key_event.is_meta_pressed() || key_event.is_alt_pressed() {
            return;
        }
        let focused_line_edit = self
            .base()
            .get_viewport()
            .and_then(|viewport| viewport.gui_get_focus_owner())
            .is_some_and(|focus| focus.try_cast::<LineEdit>().is_ok());
        if focused_line_edit {
            return;
        }
        let keycode = key_event.get_keycode();
        if keycode == Key::SPACE {
            self.on_toggle_play();
        } else if keycode == Key::R {
            self.on_restart_scene();
        } else if keycode == Key::C {
            self.on_toggle_camera_mode();
        } else if keycode == Key::F {
            self.on_toggle_phone_frame();
        } else if keycode == Key::G && self.has_renderer() {
            self.switch_renderer();
        } else if keycode == Key::H || keycode == Key::TAB {
            let is_visible = self.panel.as_ref().is_some_and(|panel| panel.is_visible());
            self.set_panel_visible(!is_visible);
        } else {
            return;
        }
        self.mark_input_handled();
    }

    fn react_to_mouse_button(&mut self, mouse: &Gd<InputEventMouseButton>) {
        let is_pressed = mouse.is_pressed();
        if is_pressed && self.is_over_ui(mouse.get_position()) {
            return;
        }
        if is_pressed {
            let focus_owner = self
                .base()
                .get_viewport()
                .and_then(|viewport| viewport.gui_get_focus_owner());
            if let Some(mut focused) = focus_owner {
                focused.release_focus();
            }
        }
        let button = mouse.get_button_index();
        if button == MouseButton::LEFT {
            if is_pressed {
                self.press_origin = mouse.get_position();
                if mouse.is_shift_pressed() {
                    self.is_pan_dragging = true;
                    self.enter_free_camera();
                } else {
                    self.is_orbit_pending = true;
                }
            } else {
                self.is_orbit_pending = false;
                self.is_orbit_dragging = false;
                self.is_pan_dragging = false;
            }
        } else if button == MouseButton::RIGHT || button == MouseButton::MIDDLE {
            self.is_pan_dragging = is_pressed;
            if is_pressed {
                self.enter_free_camera();
            }
        } else if is_pressed && button == MouseButton::WHEEL_UP {
            self.enter_free_camera();
            self.orbit_distance = self.orbit_distance.mul(0.9).max(0.1);
            self.apply_free_camera();
        } else if is_pressed && button == MouseButton::WHEEL_DOWN {
            self.enter_free_camera();
            self.orbit_distance = self.orbit_distance.mul(1.1).min(500.0);
            self.apply_free_camera();
        }
    }

    fn react_to_mouse_motion(&mut self, motion: &Gd<InputEventMouseMotion>) {
        let mask = motion.get_button_mask().ord();
        let left = MouseButtonMask::LEFT.ord();
        let any = left | MouseButtonMask::RIGHT.ord() | MouseButtonMask::MIDDLE.ord();
        if (self.is_orbit_pending || self.is_orbit_dragging) && mask & left == 0 {
            self.is_orbit_pending = false;
            self.is_orbit_dragging = false;
        }
        if self.is_pan_dragging && mask & any == 0 {
            self.is_pan_dragging = false;
        }
        let relative = motion.get_relative();
        let drag_distance = motion.get_position().distance_to(self.press_origin);
        if self.is_orbit_pending && drag_distance >= Self::DRAG_THRESHOLD_PX {
            self.is_orbit_pending = false;
            self.is_orbit_dragging = true;
            self.enter_free_camera();
        }
        if self.is_orbit_dragging {
            self.orbit_yaw -= f64::from(relative.x) * 0.0075;
            let pitch = self.orbit_pitch - f64::from(relative.y) * 0.0075;
            self.orbit_pitch = pitch.clamp(-1.5, 1.5);
            self.apply_free_camera();
        } else if self.is_pan_dragging {
            let Some(camera) = self.find_preview().and_then(|preview| preview.bind().active_camera())
            else {
                return;
            };
            let scale = (self.orbit_distance * 0.0018) as f32;
            let basis = camera.get_global_basis();
            self.orbit_target -= basis.col_a() * (relative.x * scale);
            self.orbit_target += basis.col_b() * (relative.y * scale);
            self.apply_free_camera();
        }
    }

    const PANEL_WIDTH: f32 = 304.0;
    const STATS_INTERVAL: Duration = Duration::from_millis(100);
    const DRAG_THRESHOLD_PX: f32 = 4.0;
    const SPEED_PRESETS: [f64; 4] = [0.25, 0.5, 1.0, 2.0];
    const RENDERERS: [&'static str; 2] = ["godot", "filament"];
    const RENDERER_TITLES: [&'static str; 2] = ["Godot", "Filament"];
    const WIDE_DOCK_WIDTH: f32 = 820.0;
    const CARD_PAD_X: f32 = 12.0;
    const STATUS_WIDTH: f32 = 340.0;
    const STATUS_LINES: i32 = 6;
    const STATUS_FONT_SIZE: i32 = 12;
}

#[godot_api]
impl SkPreviewHud {
    #[signal]
    pub fn preview_value_changed(id: GString, value: Variant);

    #[signal]
    pub fn trigger_fired(id: GString);

    #[signal]
    pub fn restart_requested();

    #[signal]
    pub fn playing_changed(playing: bool);

    #[signal]
    pub fn speed_changed(speed: f64);

    #[signal]
    pub fn renderer_changed(renderer: GString);

    pub fn show_scene(&mut self, scene: Gd<Node3D>, source: Rc<dyn HudScene>) {
        let scene_name = scene.get_name().to_string();
        self.scene = Some(scene);
        self.source = Some(source);
        self.base_mut().set_layer(100);
        self.knobs = Some(HudKnobs {
            knob: build_circle_texture(14, Color::from_rgba(0.95, 0.97, 1.0, 1.0)),
            knob_highlight: build_circle_texture(16, Color::WHITE),
        });
        self.build_phone_frame();
        self.build_status_column(&scene_name);
        self.build_dock();
        self.build_panel();
        if let Some(mut viewport) = self.base().get_viewport() {
            let callable = self.callable_for("on_viewport_resized");
            if !viewport.is_connected("size_changed", &callable) {
                viewport.connect("size_changed", &callable);
            }
        }
        self.layout_for_viewport();
        self.seed_orbit_from_scene_camera();
        self.sync_controls();
        self.refresh_layers();
    }

    #[func]
    fn attach(&mut self, scene: Gd<Node3D>) {
        self.link_scene_methods(&scene);
        let source = NamedScene { node: scene.clone() };
        if !source.renderer().is_empty() {
            self.link_scene_renderer(&scene);
        }
        self.show_scene(scene, Rc::new(source));
    }

    #[func]
    fn on_viewport_resized(&mut self) {
        self.layout_for_viewport();
    }

    #[func]
    fn on_toggle_play(&mut self) {
        let next = !self.is_scene_playing();
        self.signals().playing_changed().emit(next);
        if let Some(button) = self.play_button.as_mut() {
            button.set_text(Self::play_text(next));
        }
    }

    #[func]
    fn on_restart_scene(&mut self) {
        self.signals().restart_requested().emit();
        self.signals().playing_changed().emit(true);
        self.seed_orbit_from_scene_camera();
        self.sync_controls();
    }

    #[func]
    fn on_toggle_camera_mode(&mut self) {
        let Some(preview) = self.find_preview() else {
            return;
        };
        if preview.bind().read_free_camera() {
            preview.bind().replace_free_camera(false);
            self.update_camera_labels(false);
            preview.bind().apply();
        } else {
            self.enter_free_camera();
        }
    }

    #[func]
    fn on_toggle_phone_frame(&mut self) {
        self.is_phone_frame_enabled = !self.is_phone_frame_enabled;
        let enabled = self.is_phone_frame_enabled;
        if let Some(frame) = self.phone_frame.as_mut() {
            frame.set_visible(enabled);
            frame.queue_redraw();
        }
        if let Some(button) = self.frame_button.as_mut() {
            button.set_pressed_no_signal(enabled);
        }
    }

    #[func]
    fn on_toggle_panel(&mut self) {
        let is_visible = self.panel.as_ref().is_some_and(|panel| panel.is_visible());
        self.set_panel_visible(!is_visible);
    }

    #[func]
    fn on_toggle_layers(&mut self) {
        self.are_layers_expanded = !self.are_layers_expanded;
        let expanded = self.are_layers_expanded;
        if let Some(label) = self.layers_label.as_mut() {
            label.set_visible(expanded);
        }
        self.refresh_layers();
    }

    #[func]
    fn on_set_speed(&mut self, value: f64) {
        self.signals().speed_changed().emit(value);
        self.mark_speed_buttons(value);
    }

    #[func]
    fn on_set_renderer(&mut self, renderer: GString) {
        self.signals().renderer_changed().emit(&renderer);
        self.mark_renderer_buttons(&renderer.to_string());
    }

    #[func]
    pub fn on_renderer_status_changed(&mut self, status: GString) {
        self.show_renderer_status(&status.to_string());
    }
}

#[godot_api]
impl ICanvasLayer for SkPreviewHud {
    fn process(&mut self, delta: f64) {
        if !self.scene.as_ref().is_some_and(Gd::is_instance_valid) {
            return;
        }
        self.stats_accum += resolve_duration(delta);
        if self.stats_accum < Self::STATS_INTERVAL {
            return;
        }
        self.stats_accum = Duration::ZERO;
        let fps = Engine::singleton().get_frames_per_second() as i64;
        let preview = self.find_preview().filter(|preview| preview.bind().read_is_ready());
        let text = match &preview {
            Some(preview) => {
                let stats = preview.bind().read_stats();
                let instances = stats.read_number("instances", 0.0) as i64;
                let instance_text = if instances >= 1000 {
                    format!("{:.1}k", instances as f64 / 1000.0)
                } else {
                    instances.to_string()
                };
                let sim_time = preview.bind().sim_time();
                format!("{fps} FPS  ·  {sim_time:.1}s  ·  {instance_text} inst")
            }
            None => format!("{fps} FPS  ·  loading"),
        };
        if let Some(label) = self.stats_label.as_mut() {
            label.set_text(&text);
        }
        if let Some(preview) = preview {
            let is_free = preview.bind().read_free_camera();
            self.update_camera_labels(is_free);
            self.refresh_layers();
        }
        let is_playing = self.is_scene_playing();
        if let Some(button) = self.play_button.as_mut() {
            button.set_text(Self::play_text(is_playing));
        }
        if let Some(source) = self.source.clone() {
            self.mark_renderer_buttons(&source.renderer());
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        let Ok(mouse) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        if mouse.is_pressed() {
            return;
        }
        let button = mouse.get_button_index();
        if button == MouseButton::LEFT {
            self.is_orbit_pending = false;
            self.is_orbit_dragging = false;
            self.is_pan_dragging = false;
        } else if button == MouseButton::RIGHT || button == MouseButton::MIDDLE {
            self.is_pan_dragging = false;
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if !self.scene.as_ref().is_some_and(Gd::is_instance_valid) {
            return;
        }
        if let Ok(key) = event.clone().try_cast::<InputEventKey>() {
            self.react_to_key(&key);
        } else if let Ok(mouse) = event.clone().try_cast::<InputEventMouseButton>() {
            self.react_to_mouse_button(&mouse);
        } else if let Ok(motion) = event.try_cast::<InputEventMouseMotion>() {
            self.react_to_mouse_motion(&motion);
        }
    }
}

struct SpeedButton {
    preset: f64,
    button: Gd<Button>,
}

struct RendererButton {
    renderer: &'static str,
    button: Gd<Button>,
}

#[derive(Clone)]
pub(crate) struct HudKnobs {
    pub(crate) knob: Option<Gd<ImageTexture>>,
    pub(crate) knob_highlight: Option<Gd<ImageTexture>>,
}
