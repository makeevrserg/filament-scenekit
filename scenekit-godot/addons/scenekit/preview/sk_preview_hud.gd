@tool
class_name SKPreviewHud
extends CanvasLayer

const PHONE_ASPECT := 1206.0 / 2622.0
const PANEL_WIDTH := 304.0
const STATS_INTERVAL := 0.1
const DRAG_THRESHOLD_PX := 4.0
const SPEED_PRESETS: Array[float] = [0.25, 0.5, 1.0, 2.0]

const COL_GLASS := Color(0.075, 0.082, 0.102, 0.88)
const COL_GLASS_BORDER := Color(1.0, 1.0, 1.0, 0.11)
const COL_CARD := Color(1.0, 1.0, 1.0, 0.045)
const COL_CARD_BORDER := Color(1.0, 1.0, 1.0, 0.07)
const COL_BTN := Color(1.0, 1.0, 1.0, 0.075)
const COL_BTN_HOVER := Color(1.0, 1.0, 1.0, 0.14)
const COL_BTN_PRESSED := Color(1.0, 1.0, 1.0, 0.22)
const COL_ACCENT := Color(0.24, 0.54, 0.98, 0.95)
const COL_ACCENT_HOVER := Color(0.32, 0.61, 1.0, 1.0)
const COL_ACCENT_SOFT := Color(0.24, 0.54, 0.98, 0.24)
const COL_TEXT := Color(0.94, 0.95, 0.98)
const COL_MUTED := Color(0.60, 0.66, 0.76)

var _scene: SKScene
var _panel: PanelContainer
var _dock: PanelContainer
var _status_pill: PanelContainer
var _play_button: Button
var _cam_button: Button
var _frame_button: Button
var _controls_button: Button
var _cam_badge: Button
var _stats_label: Label
var _layers_toggle: Button
var _layers_label: Label
var _phone_frame: Control
var _speed_sep: ColorRect
var _speed_buttons: Dictionary = {}
var _binding_syncs: Array[Callable] = []

var _slider_knob: ImageTexture
var _slider_knob_hl: ImageTexture

var _stats_accum := 0.0
var _phone_frame_enabled := true
var _layers_expanded := false
var _orbit_target := Vector3.ZERO
var _orbit_distance := 5.0
var _orbit_yaw := 0.0
var _orbit_pitch := 0.0
var _press_origin := Vector2.ZERO
var _pending_orbit := false
var _dragging_orbit := false
var _dragging_pan := false


static func resolve_number_range(binding: SKBinding, initial: float) -> Dictionary:
	var has_range := binding.maximum > binding.minimum
	var slider_min := binding.minimum if has_range else minf(0.0, initial)
	var slider_max := binding.maximum if has_range else maxf(1.0, maxf(absf(initial) * 2.0, 10.0))
	if not has_range and binding.id.contains("elapsed"):
		slider_min = 0.0
		slider_max = 1.0
	var span := slider_max - slider_min
	var step := 0.005 if span <= 2.0 else (0.05 if span <= 20.0 else 0.1)
	return {
		"has_range": has_range,
		"slider_min": slider_min,
		"slider_max": slider_max,
		"step": step,
		"spin_min": binding.minimum if has_range else -1000000.0,
		"spin_max": binding.maximum if has_range else 1000000.0,
	}


func attach(scene: SKScene) -> void:
	_scene = scene
	layer = 100
	_slider_knob = _build_circle_texture(14, Color(0.95, 0.97, 1.0, 1.0))
	_slider_knob_hl = _build_circle_texture(16, Color(1.0, 1.0, 1.0, 1.0))
	_build_phone_frame()
	_build_status_pill()
	_build_dock()
	_build_panel()
	if get_viewport() != null and not get_viewport().size_changed.is_connected(_layout_for_viewport):
		get_viewport().size_changed.connect(_layout_for_viewport)
	_layout_for_viewport()
	_seed_orbit_from_scene_camera()
	_sync_controls()
	_refresh_layers()


func _process(delta: float) -> void:
	if _scene == null or not is_instance_valid(_scene):
		return
	_stats_accum += delta
	if _stats_accum < STATS_INTERVAL:
		return
	_stats_accum = 0.0
	var preview := _scene.preview()
	var fps := Engine.get_frames_per_second()
	if preview != null and preview.is_ready:
		var inst := int(preview.stats.get("instances", 0))
		var inst_text := "%.1fk" % (inst / 1000.0) if inst >= 1000 else str(inst)
		_stats_label.text = "%d FPS  ·  %.1fs  ·  %s inst" % [fps, preview.sim_time(), inst_text]
		_update_camera_labels(preview.free_camera)
		_refresh_layers()
	else:
		_stats_label.text = "%d FPS  ·  loading" % fps
	_play_button.text = "⏸  Pause" if _scene.playing else "▶  Play"


func _refresh_layers() -> void:
	if _layers_label == null or _scene == null or not is_instance_valid(_scene):
		return
	var preview := _scene.preview()
	var states: Dictionary = preview.layer_states() if preview != null and preview.is_ready else {}
	if _layers_toggle != null:
		var arrow := "▾" if _layers_expanded else "▸"
		_layers_toggle.text = "%s  State Machine (%d)" % [arrow, states.size()]
	if not _layers_expanded:
		return
	if states.is_empty():
		_layers_label.text = "No layers"
		return
	var parts := PackedStringArray()
	var keys := states.keys()
	keys.sort()
	for key in keys:
		parts.append("%s  →  %s" % [String(key), String(states[key])])
	_layers_label.text = "\n".join(parts)


func _layout_for_viewport() -> void:
	var vp := get_viewport()
	if vp == null:
		return
	var size := vp.get_visible_rect().size
	if _panel != null:
		var tight := size.x < 760.0
		var width := minf(PANEL_WIDTH, maxf(size.x - 28.0, 180.0)) if tight else PANEL_WIDTH
		_panel.offset_left = -(width + 14.0)
		_panel.offset_top = 58.0 if tight else 14.0
	var show_speeds := size.x >= 640.0
	if _speed_sep != null:
		_speed_sep.visible = show_speeds
	for btn: Button in _speed_buttons.values():
		btn.visible = show_speeds


func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mouse := event as InputEventMouseButton
		if not mouse.pressed:
			if mouse.button_index == MOUSE_BUTTON_LEFT:
				_pending_orbit = false
				_dragging_orbit = false
				_dragging_pan = false
			elif mouse.button_index == MOUSE_BUTTON_RIGHT or mouse.button_index == MOUSE_BUTTON_MIDDLE:
				_dragging_pan = false


func _unhandled_input(event: InputEvent) -> void:
	if _scene == null or not is_instance_valid(_scene):
		return
	if event is InputEventKey:
		_handle_key_input(event as InputEventKey)
		return
	if event is InputEventMouseButton:
		_handle_mouse_button(event as InputEventMouseButton)
	elif event is InputEventMouseMotion:
		_handle_mouse_motion(event as InputEventMouseMotion)


func _is_over_ui(pos: Vector2) -> bool:
	if _panel != null and _panel.visible and _panel.get_global_rect().has_point(pos):
		return true
	if _dock != null and _dock.visible and _dock.get_global_rect().has_point(pos):
		return true
	if _status_pill != null and _status_pill.visible and _status_pill.get_global_rect().has_point(pos):
		return true
	return false


func _handle_key_input(key_event: InputEventKey) -> void:
	if not key_event.pressed or key_event.echo:
		return
	if key_event.ctrl_pressed or key_event.meta_pressed or key_event.alt_pressed:
		return
	if get_viewport().gui_get_focus_owner() is LineEdit:
		return
	match key_event.keycode:
		KEY_SPACE:
			_toggle_play()
			get_viewport().set_input_as_handled()
		KEY_R:
			_restart_scene()
			get_viewport().set_input_as_handled()
		KEY_C:
			_toggle_camera_mode()
			get_viewport().set_input_as_handled()
		KEY_F:
			_toggle_phone_frame()
			get_viewport().set_input_as_handled()
		KEY_H, KEY_TAB:
			_set_panel_visible(not _panel.visible)
			get_viewport().set_input_as_handled()


func _handle_mouse_button(mouse: InputEventMouseButton) -> void:
	if mouse.pressed and _is_over_ui(mouse.position):
		return
	if mouse.pressed:
		var focused := get_viewport().gui_get_focus_owner()
		if focused != null:
			focused.release_focus()
	if mouse.button_index == MOUSE_BUTTON_LEFT:
		if mouse.pressed:
			_press_origin = mouse.position
			if mouse.shift_pressed:
				_dragging_pan = true
				_enter_free_camera()
			else:
				_pending_orbit = true
		else:
			_pending_orbit = false
			_dragging_orbit = false
			_dragging_pan = false
	elif mouse.button_index == MOUSE_BUTTON_RIGHT or mouse.button_index == MOUSE_BUTTON_MIDDLE:
		_dragging_pan = mouse.pressed
		if mouse.pressed:
			_enter_free_camera()
	elif mouse.pressed and mouse.button_index == MOUSE_BUTTON_WHEEL_UP:
		_enter_free_camera()
		_orbit_distance = maxf(0.1, _orbit_distance * 0.9)
		_apply_free_camera()
	elif mouse.pressed and mouse.button_index == MOUSE_BUTTON_WHEEL_DOWN:
		_enter_free_camera()
		_orbit_distance = minf(500.0, _orbit_distance * 1.1)
		_apply_free_camera()


func _handle_mouse_motion(motion: InputEventMouseMotion) -> void:
	if (_pending_orbit or _dragging_orbit) and (motion.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
		_pending_orbit = false
		_dragging_orbit = false
	if _dragging_pan and (motion.button_mask & (MOUSE_BUTTON_MASK_LEFT | MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE)) == 0:
		_dragging_pan = false
	if _pending_orbit and motion.position.distance_to(_press_origin) >= DRAG_THRESHOLD_PX:
		_pending_orbit = false
		_dragging_orbit = true
		_enter_free_camera()
	if _dragging_orbit:
		_orbit_yaw -= motion.relative.x * 0.0075
		_orbit_pitch = clampf(_orbit_pitch - motion.relative.y * 0.0075, -1.5, 1.5)
		_apply_free_camera()
	elif _dragging_pan:
		var preview := _scene.preview()
		var camera: Camera3D = preview.active_camera() if preview != null else null
		if camera != null:
			var scale := _orbit_distance * 0.0018
			_orbit_target -= camera.global_basis.x * (motion.relative.x * scale)
			_orbit_target += camera.global_basis.y * (motion.relative.y * scale)
			_apply_free_camera()


func _build_phone_frame() -> void:
	_phone_frame = _PhoneFrameOverlay.new()
	_phone_frame.set_anchors_preset(Control.PRESET_FULL_RECT)
	_phone_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_phone_frame.visible = _phone_frame_enabled
	add_child(_phone_frame)


func _build_status_pill() -> void:
	_status_pill = PanelContainer.new()
	_status_pill.mouse_filter = Control.MOUSE_FILTER_STOP
	_status_pill.offset_left = 14.0
	_status_pill.offset_top = 14.0
	_status_pill.add_theme_stylebox_override("panel", _make_box(COL_GLASS, COL_GLASS_BORDER, 18, 12, 6))
	add_child(_status_pill)

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	_status_pill.add_child(row)

	var title := Label.new()
	title.text = String(_scene.name)
	title.add_theme_font_size_override("font_size", 13)
	title.add_theme_color_override("font_color", COL_TEXT)
	row.add_child(title)

	var sep := ColorRect.new()
	sep.color = COL_GLASS_BORDER
	sep.custom_minimum_size = Vector2(1.0, 14.0)
	sep.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(sep)

	_stats_label = Label.new()
	_stats_label.text = "0 FPS"
	_stats_label.add_theme_font_size_override("font_size", 12)
	_stats_label.add_theme_color_override("font_color", COL_MUTED)
	row.add_child(_stats_label)

	_cam_badge = _make_pill_button("Scene Cam", false)
	_cam_badge.add_theme_font_size_override("font_size", 11)
	_cam_badge.pressed.connect(_toggle_camera_mode)
	row.add_child(_cam_badge)


func _build_dock() -> void:
	var holder := CenterContainer.new()
	holder.mouse_filter = Control.MOUSE_FILTER_IGNORE
	holder.anchor_left = 0.0
	holder.anchor_right = 1.0
	holder.anchor_top = 1.0
	holder.anchor_bottom = 1.0
	holder.offset_top = -62.0
	holder.offset_bottom = -14.0
	add_child(holder)

	_dock = PanelContainer.new()
	_dock.mouse_filter = Control.MOUSE_FILTER_STOP
	_dock.add_theme_stylebox_override("panel", _make_box(COL_GLASS, COL_GLASS_BORDER, 22, 10, 6))
	holder.add_child(_dock)

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	_dock.add_child(row)

	_play_button = _make_pill_button("⏸  Pause", true)
	_play_button.custom_minimum_size.x = 88.0
	_play_button.tooltip_text = "Play / Pause (Space)"
	_play_button.pressed.connect(_toggle_play)
	row.add_child(_play_button)

	var restart_btn := _make_pill_button("↺", false)
	restart_btn.custom_minimum_size.x = 34.0
	restart_btn.tooltip_text = "Restart scene (R)"
	restart_btn.pressed.connect(_restart_scene)
	row.add_child(restart_btn)

	_speed_sep = _make_vsep()
	row.add_child(_speed_sep)

	for preset in SPEED_PRESETS:
		var label := "%sx" % String.num(preset)
		var btn := _make_pill_button(label, false)
		btn.toggle_mode = true
		btn.tooltip_text = "Playback speed %s" % label
		btn.pressed.connect(func(): _set_speed(preset))
		_speed_buttons[preset] = btn
		row.add_child(btn)

	row.add_child(_make_vsep())

	_cam_button = _make_pill_button("Scene Cam", false)
	_cam_button.tooltip_text = "Toggle Scene Cam / Free Orbit Cam (C)"
	_cam_button.pressed.connect(_toggle_camera_mode)
	row.add_child(_cam_button)

	_frame_button = _make_pill_button("Phone", false)
	_frame_button.toggle_mode = true
	_frame_button.tooltip_text = "Toggle 9:19.5 phone frame (F)"
	_frame_button.pressed.connect(_toggle_phone_frame)
	row.add_child(_frame_button)

	_controls_button = _make_pill_button("Controls", false)
	_controls_button.toggle_mode = true
	_controls_button.button_pressed = true
	_controls_button.tooltip_text = "Show / Hide Controls (H / Tab)"
	_controls_button.pressed.connect(func(): _set_panel_visible(not _panel.visible))
	row.add_child(_controls_button)


func _build_panel() -> void:
	_panel = PanelContainer.new()
	_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_panel.anchor_left = 1.0
	_panel.anchor_right = 1.0
	_panel.anchor_top = 0.0
	_panel.anchor_bottom = 1.0
	_panel.offset_left = -(PANEL_WIDTH + 14.0)
	_panel.offset_right = -14.0
	_panel.offset_top = 14.0
	_panel.offset_bottom = -74.0
	_panel.add_theme_stylebox_override("panel", _make_box(COL_GLASS, COL_GLASS_BORDER, 14, 12, 12))
	add_child(_panel)

	var root_col := VBoxContainer.new()
	root_col.add_theme_constant_override("separation", 10)
	_panel.add_child(root_col)

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	root_col.add_child(scroll)

	var content := VBoxContainer.new()
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override("separation", 10)
	scroll.add_child(content)

	_build_bindings_section(content)
	_build_layers_section(content)

	var hint := Label.new()
	hint.text = "Space Play · R Reset · Drag Orbit · Scroll Zoom · H Hide"
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_font_size_override("font_size", 10)
	hint.add_theme_color_override("font_color", COL_MUTED)
	root_col.add_child(hint)


func _build_bindings_section(content: VBoxContainer) -> void:
	var triggers: HFlowContainer = null
	var bindings_box: VBoxContainer = null
	for binding in _scene.bindings:
		if binding == null or binding.id == "":
			continue
		if binding.kind == "trigger":
			if triggers == null:
				triggers = HFlowContainer.new()
				triggers.add_theme_constant_override("h_separation", 6)
				triggers.add_theme_constant_override("v_separation", 6)
			var fire_btn := _make_pill_button("▶  " + binding.id, false)
			fire_btn.add_theme_stylebox_override("normal", _make_box(COL_ACCENT_SOFT, COL_ACCENT, 8, 10, 5))
			fire_btn.add_theme_stylebox_override("hover", _make_box(COL_ACCENT, COL_ACCENT_HOVER, 8, 10, 5))
			fire_btn.add_theme_stylebox_override("pressed", _make_box(COL_ACCENT, Color.WHITE, 8, 10, 5))
			fire_btn.pressed.connect(func(): _scene.fire_trigger(binding.id))
			triggers.add_child(fire_btn)
		else:
			if bindings_box == null:
				bindings_box = VBoxContainer.new()
				bindings_box.add_theme_constant_override("separation", 10)
			match binding.kind:
				"bool":
					bindings_box.add_child(_build_bool_row(binding))
				"enum":
					bindings_box.add_child(_build_enum_row(binding))
				_:
					bindings_box.add_child(_build_number_row(binding))

	if triggers != null:
		var trig_card := _make_card("TRIGGERS")
		trig_card.get_child(0).add_child(triggers)
		content.add_child(trig_card)

	if bindings_box != null:
		var bind_card := _make_card("BINDINGS", true)
		bind_card.get_child(0).add_child(bindings_box)
		content.add_child(bind_card)


func _build_layers_section(content: VBoxContainer) -> void:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _make_box(COL_CARD, COL_CARD_BORDER, 10, 10, 8))
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 6)
	card.add_child(box)

	_layers_toggle = Button.new()
	_layers_toggle.text = "▸  State Machine"
	_layers_toggle.flat = true
	_layers_toggle.alignment = HORIZONTAL_ALIGNMENT_LEFT
	_layers_toggle.focus_mode = Control.FOCUS_NONE
	_layers_toggle.add_theme_font_size_override("font_size", 11)
	_layers_toggle.add_theme_color_override("font_color", COL_MUTED)
	_layers_toggle.add_theme_color_override("font_hover_color", COL_TEXT)
	_layers_toggle.pressed.connect(func():
		_layers_expanded = not _layers_expanded
		_layers_label.visible = _layers_expanded
		_refresh_layers())
	box.add_child(_layers_toggle)

	_layers_label = Label.new()
	_layers_label.visible = false
	_layers_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_layers_label.add_theme_font_size_override("font_size", 11)
	_layers_label.add_theme_color_override("font_color", Color(0.74, 0.81, 0.90))
	box.add_child(_layers_label)
	content.add_child(card)


func _make_card(heading: String, with_reset := false) -> PanelContainer:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _make_box(COL_CARD, COL_CARD_BORDER, 10, 10, 10))
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 8)
	card.add_child(box)

	var header := HBoxContainer.new()
	var label := Label.new()
	label.text = heading
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.add_theme_font_size_override("font_size", 10)
	label.add_theme_color_override("font_color", COL_MUTED)
	header.add_child(label)
	if with_reset:
		var reset_btn := Button.new()
		reset_btn.text = "Reset"
		reset_btn.flat = true
		reset_btn.focus_mode = Control.FOCUS_NONE
		reset_btn.add_theme_font_size_override("font_size", 11)
		reset_btn.add_theme_color_override("font_color", COL_ACCENT)
		reset_btn.add_theme_color_override("font_hover_color", COL_ACCENT_HOVER)
		reset_btn.pressed.connect(_reset_bindings_only)
		header.add_child(reset_btn)
	box.add_child(header)
	return card


func _build_number_row(binding: SKBinding) -> Control:
	var wrapper := VBoxContainer.new()
	wrapper.add_theme_constant_override("separation", 4)
	var top := HBoxContainer.new()
	var label := Label.new()
	label.text = binding.id
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.add_theme_font_size_override("font_size", 12)
	label.add_theme_color_override("font_color", COL_TEXT)
	top.add_child(label)

	var initial := float(_scene.preview_values.get(binding.id, binding.default_number))
	var cfg := resolve_number_range(binding, initial)
	var has_range := bool(cfg.has_range)
	var spin := SpinBox.new()
	spin.min_value = float(cfg.spin_min)
	spin.max_value = float(cfg.spin_max)
	spin.step = 0.001
	spin.allow_greater = not has_range
	spin.allow_lesser = not has_range
	spin.custom_minimum_size = Vector2(78.0, 24.0)
	spin.value = initial
	var edit := spin.get_line_edit()
	if edit != null:
		edit.add_theme_font_size_override("font_size", 12)
		edit.add_theme_color_override("font_color", COL_TEXT)
		edit.add_theme_stylebox_override("normal", _make_box(Color(0.03, 0.035, 0.045, 0.9), COL_CARD_BORDER, 6, 6, 2))
		edit.add_theme_stylebox_override("focus", _make_box(Color(0.03, 0.035, 0.045, 0.95), COL_ACCENT, 6, 6, 2))
	top.add_child(spin)
	wrapper.add_child(top)

	var slider := HSlider.new()
	slider.focus_mode = Control.FOCUS_NONE
	slider.min_value = float(cfg.slider_min)
	slider.max_value = float(cfg.slider_max)
	slider.step = float(cfg.step)
	slider.value = clampf(initial, slider.min_value, slider.max_value)
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_style_slider(slider)
	wrapper.add_child(slider)

	var updating := [false]
	slider.value_changed.connect(func(v: float):
		if updating[0]:
			return
		updating[0] = true
		spin.value = v
		_scene.set_preview_value(binding.id, v)
		updating[0] = false)
	spin.value_changed.connect(func(v: float):
		if updating[0]:
			return
		updating[0] = true
		slider.value = clampf(v, slider.min_value, slider.max_value)
		_scene.set_preview_value(binding.id, v)
		updating[0] = false)
	_binding_syncs.append(func():
		var current := float(_scene.preview_values.get(binding.id, binding.default_number))
		updating[0] = true
		spin.value = current
		slider.value = clampf(current, slider.min_value, slider.max_value)
		updating[0] = false)
	return wrapper


func _build_bool_row(binding: SKBinding) -> Control:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = binding.id
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.add_theme_font_size_override("font_size", 12)
	label.add_theme_color_override("font_color", COL_TEXT)
	row.add_child(label)

	var initial := bool(_scene.preview_values.get(binding.id, binding.default_bool))
	var toggle := _make_pill_button("ON" if initial else "OFF", false)
	toggle.toggle_mode = true
	toggle.button_pressed = initial
	toggle.custom_minimum_size.x = 54.0
	toggle.toggled.connect(func(on: bool):
		toggle.text = "ON" if on else "OFF"
		_scene.set_preview_value(binding.id, on))
	row.add_child(toggle)
	_binding_syncs.append(func():
		var current := bool(_scene.preview_values.get(binding.id, binding.default_bool))
		toggle.set_pressed_no_signal(current)
		toggle.text = "ON" if current else "OFF")
	return row


func _build_enum_row(binding: SKBinding) -> Control:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = binding.id
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.add_theme_font_size_override("font_size", 12)
	label.add_theme_color_override("font_color", COL_TEXT)
	row.add_child(label)

	var picker := OptionButton.new()
	picker.focus_mode = Control.FOCUS_NONE
	picker.add_theme_font_size_override("font_size", 12)
	picker.add_theme_color_override("font_color", COL_TEXT)
	picker.add_theme_stylebox_override("normal", _make_box(COL_BTN, COL_CARD_BORDER, 7, 10, 4))
	picker.add_theme_stylebox_override("hover", _make_box(COL_BTN_HOVER, COL_GLASS_BORDER, 7, 10, 4))
	picker.add_theme_stylebox_override("pressed", _make_box(COL_BTN_PRESSED, COL_ACCENT, 7, 10, 4))
	for option in binding.options:
		picker.add_item(option)
	var select_current := func():
		var current := String(_scene.preview_values.get(binding.id, binding.initial_value()))
		var idx := Array(binding.options).find(current)
		if idx >= 0:
			picker.select(idx)
	select_current.call()
	picker.item_selected.connect(func(i: int):
		if i >= 0 and i < binding.options.size():
			_scene.set_preview_value(binding.id, binding.options[i]))
	row.add_child(picker)
	_binding_syncs.append(select_current)
	return row


func _sync_controls() -> void:
	_play_button.text = "⏸  Pause" if _scene.playing else "▶  Play"
	var preview := _scene.preview()
	_update_camera_labels(preview != null and preview.free_camera)
	_frame_button.set_pressed_no_signal(_phone_frame_enabled)
	_controls_button.set_pressed_no_signal(_panel.visible)
	for preset in _speed_buttons:
		var btn: Button = _speed_buttons[preset]
		btn.set_pressed_no_signal(is_equal_approx(_scene.preview_speed, float(preset)))
	for sync_fn in _binding_syncs:
		sync_fn.call()


func _update_camera_labels(is_free: bool) -> void:
	var text := "Free Cam" if is_free else "Scene Cam"
	_cam_button.text = text
	_cam_badge.text = text


func _set_speed(value: float) -> void:
	_scene.preview_speed = value
	for preset in _speed_buttons:
		var btn: Button = _speed_buttons[preset]
		btn.set_pressed_no_signal(is_equal_approx(value, float(preset)))


func _reset_bindings_only() -> void:
	for binding in _scene.bindings:
		if binding == null or binding.id == "" or binding.kind == "trigger":
			continue
		_scene.set_preview_value(binding.id, binding.initial_value())
	for sync_fn in _binding_syncs:
		sync_fn.call()


func _toggle_play() -> void:
	_scene.playing = not _scene.playing
	_play_button.text = "⏸  Pause" if _scene.playing else "▶  Play"


func _restart_scene() -> void:
	_scene.restart_preview()
	_scene.playing = true
	_seed_orbit_from_scene_camera()
	_sync_controls()


func _toggle_camera_mode() -> void:
	var preview := _scene.preview()
	if preview == null:
		return
	if preview.free_camera:
		preview.free_camera = false
		_update_camera_labels(false)
		preview.apply()
	else:
		_enter_free_camera()


func _enter_free_camera() -> void:
	var preview := _scene.preview()
	if preview == null or preview.free_camera:
		return
	_seed_orbit_from_scene_camera()
	preview.free_camera = true
	_update_camera_labels(true)


func _seed_orbit_from_scene_camera() -> void:
	var preview := _scene.preview()
	if preview == null:
		return
	var camera := preview.active_camera()
	var xf := camera.global_transform if (camera != null and camera.is_inside_tree()) else preview.scene_camera_transform()
	var pos := xf.origin
	var forward := -xf.basis.z.normalized()
	var dist_to_origin := forward.dot(-pos)
	_orbit_distance = dist_to_origin if dist_to_origin > 0.25 else maxf(pos.length(), 0.25)
	_orbit_target = pos + forward * _orbit_distance
	var offset := pos - _orbit_target
	if offset.length_squared() > 1e-6:
		var dir := offset / offset.length()
		_orbit_pitch = clampf(asin(clampf(dir.y, -1.0, 1.0)), -1.5, 1.5)
		_orbit_yaw = atan2(dir.x, dir.z)


func _apply_free_camera() -> void:
	var preview := _scene.preview()
	if preview == null:
		return
	var camera := preview.active_camera()
	if camera == null:
		return
	var cos_pitch := cos(_orbit_pitch)
	var offset := Vector3(
		sin(_orbit_yaw) * cos_pitch,
		sin(_orbit_pitch),
		cos(_orbit_yaw) * cos_pitch,
	) * _orbit_distance
	camera.look_at_from_position(_orbit_target + offset, _orbit_target, Vector3.UP)


func _toggle_phone_frame() -> void:
	_phone_frame_enabled = not _phone_frame_enabled
	_phone_frame.visible = _phone_frame_enabled
	_frame_button.set_pressed_no_signal(_phone_frame_enabled)
	_phone_frame.queue_redraw()


func _set_panel_visible(show_panel: bool) -> void:
	_panel.visible = show_panel
	_controls_button.set_pressed_no_signal(show_panel)


func _make_pill_button(label_text: String, accent: bool) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.focus_mode = Control.FOCUS_NONE
	btn.add_theme_font_size_override("font_size", 12)
	btn.add_theme_color_override("font_color", COL_TEXT)
	btn.add_theme_color_override("font_hover_color", Color.WHITE)
	btn.add_theme_color_override("font_pressed_color", Color.WHITE)
	btn.add_theme_color_override("font_hover_pressed_color", Color.WHITE)
	if accent:
		btn.add_theme_stylebox_override("normal", _make_box(COL_ACCENT, COL_ACCENT_HOVER, 14, 12, 6))
		btn.add_theme_stylebox_override("hover", _make_box(COL_ACCENT_HOVER, Color.WHITE, 14, 12, 6))
		btn.add_theme_stylebox_override("pressed", _make_box(COL_ACCENT, COL_ACCENT_HOVER, 14, 12, 6))
		btn.add_theme_stylebox_override("hover_pressed", _make_box(COL_ACCENT_HOVER, Color.WHITE, 14, 12, 6))
	else:
		btn.add_theme_stylebox_override("normal", _make_box(COL_BTN, Color(0, 0, 0, 0), 14, 10, 6))
		btn.add_theme_stylebox_override("hover", _make_box(COL_BTN_HOVER, COL_GLASS_BORDER, 14, 10, 6))
		btn.add_theme_stylebox_override("pressed", _make_box(COL_ACCENT, COL_ACCENT_HOVER, 14, 10, 6))
		btn.add_theme_stylebox_override("hover_pressed", _make_box(COL_ACCENT_HOVER, Color.WHITE, 14, 10, 6))
	return btn


func _make_vsep() -> ColorRect:
	var sep := ColorRect.new()
	sep.color = COL_GLASS_BORDER
	sep.custom_minimum_size = Vector2(1.0, 20.0)
	sep.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return sep


func _style_slider(slider: HSlider) -> void:
	var track := StyleBoxFlat.new()
	track.bg_color = Color(1.0, 1.0, 1.0, 0.14)
	track.set_corner_radius_all(3)
	track.content_margin_top = 2.0
	track.content_margin_bottom = 2.0
	var fill := StyleBoxFlat.new()
	fill.bg_color = COL_ACCENT
	fill.set_corner_radius_all(3)
	fill.content_margin_top = 2.0
	fill.content_margin_bottom = 2.0
	var fill_hl := StyleBoxFlat.new()
	fill_hl.bg_color = COL_ACCENT_HOVER
	fill_hl.set_corner_radius_all(3)
	fill_hl.content_margin_top = 2.0
	fill_hl.content_margin_bottom = 2.0
	slider.add_theme_stylebox_override("slider", track)
	slider.add_theme_stylebox_override("grabber_area", fill)
	slider.add_theme_stylebox_override("grabber_area_highlight", fill_hl)
	if _slider_knob != null:
		slider.add_theme_icon_override("grabber", _slider_knob)
	if _slider_knob_hl != null:
		slider.add_theme_icon_override("grabber_highlight", _slider_knob_hl)


static func _make_box(bg: Color, border: Color, radius: int, pad_x: int, pad_y: int) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = bg
	style.border_color = border
	style.set_border_width_all(1 if border.a > 0.0 else 0)
	style.set_corner_radius_all(radius)
	style.content_margin_left = pad_x
	style.content_margin_right = pad_x
	style.content_margin_top = pad_y
	style.content_margin_bottom = pad_y
	return style


static func _build_circle_texture(diameter: int, tint: Color) -> ImageTexture:
	var img := Image.create(diameter, diameter, false, Image.FORMAT_RGBA8)
	var center := (diameter - 1) * 0.5
	var radius := diameter * 0.5 - 0.8
	for y in diameter:
		for x in diameter:
			var dist := Vector2(x - center, y - center).length()
			var alpha := clampf(radius - dist + 0.7, 0.0, 1.0)
			img.set_pixel(x, y, Color(tint.r, tint.g, tint.b, tint.a * alpha))
	return ImageTexture.create_from_image(img)


class _PhoneFrameOverlay extends Control:
	func _notification(what: int) -> void:
		if what == NOTIFICATION_RESIZED:
			queue_redraw()

	func _draw() -> void:
		var vp := size
		if vp.x <= 1.0 or vp.y <= 1.0:
			return
		var frame_h := vp.y
		var frame_w := frame_h * PHONE_ASPECT
		if frame_w > vp.x:
			frame_w = vp.x
			frame_h = frame_w / PHONE_ASPECT
		var left := (vp.x - frame_w) * 0.5
		var top := (vp.y - frame_h) * 0.5
		var shade := Color(0.0, 0.0, 0.0, 0.56)
		var border := Color(1.0, 1.0, 1.0, 0.18)
		if left > 0.5:
			draw_rect(Rect2(0.0, 0.0, left, vp.y), shade)
			draw_rect(Rect2(left + frame_w, 0.0, vp.x - left - frame_w, vp.y), shade)
			draw_line(Vector2(left, top), Vector2(left, top + frame_h), border, 1.0)
			draw_line(Vector2(left + frame_w, top), Vector2(left + frame_w, top + frame_h), border, 1.0)
		if top > 0.5:
			draw_rect(Rect2(left, 0.0, frame_w, top), shade)
			draw_rect(Rect2(left, top + frame_h, frame_w, vp.y - top - frame_h), shade)
			draw_line(Vector2(left, top), Vector2(left + frame_w, top), border, 1.0)
			draw_line(Vector2(left, top + frame_h), Vector2(left + frame_w, top + frame_h), border, 1.0)
