@tool
class_name SKPreviewHud
extends CanvasLayer

const PHONE_ASPECT := 1206.0 / 2622.0
const PANEL_WIDTH := 330.0
const STATS_INTERVAL := 0.1

var _scene: SKScene
var _panel: PanelContainer
var _show_button: Button
var _play_button: Button
var _cam_button: Button
var _frame_button: Button
var _speed_slider: HSlider
var _speed_value: Label
var _stats_label: Label
var _layers_label: Label
var _phone_frame: Control
var _binding_syncs: Array[Callable] = []

var _stats_accum := 0.0
var _phone_frame_enabled := false
var _orbit_target := Vector3.ZERO
var _orbit_distance := 5.0
var _orbit_yaw := 0.0
var _orbit_pitch := 0.0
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
	_build_phone_frame()
	_build_panel()
	_seed_orbit_from_scene_camera()
	_sync_controls()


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
		_stats_label.text = "%d FPS | t=%.2fs | %d inst | %.1fms" % [
			fps,
			preview.sim_time(),
			int(preview.stats.get("instances", 0)),
			float(preview.stats.get("tick_ms", 0.0)) + float(preview.stats.get("apply_ms", 0.0)),
		]
		var states := preview.layer_states()
		if states.is_empty():
			_layers_label.visible = false
		else:
			var parts := PackedStringArray()
			var keys := states.keys()
			keys.sort()
			for key in keys:
				parts.append("%s: %s" % [String(key), String(states[key])])
			_layers_label.text = "\n".join(parts)
			_layers_label.visible = true
		_cam_button.text = "Free Cam [C]" if preview.free_camera else "Scene Cam [C]"
	else:
		_stats_label.text = "%d FPS | loading..." % fps
	_play_button.text = "Pause [Space]" if _scene.playing else "Play [Space]"


func _input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mouse := event as InputEventMouseButton
		if not mouse.pressed:
			if mouse.button_index == MOUSE_BUTTON_LEFT:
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
		KEY_H:
			_set_panel_visible(not _panel.visible)
			get_viewport().set_input_as_handled()


func _handle_mouse_button(mouse: InputEventMouseButton) -> void:
	if mouse.pressed and _panel.visible and _panel.get_global_rect().has_point(mouse.position):
		return
	if mouse.pressed:
		var focused := get_viewport().gui_get_focus_owner()
		if focused != null:
			focused.release_focus()
	if mouse.button_index == MOUSE_BUTTON_LEFT:
		if mouse.pressed:
			if mouse.shift_pressed:
				_dragging_pan = true
			else:
				_dragging_orbit = true
			_enter_free_camera()
		else:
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
	if _dragging_orbit and (motion.button_mask & MOUSE_BUTTON_MASK_LEFT) == 0:
		_dragging_orbit = false
	if _dragging_pan and (motion.button_mask & (MOUSE_BUTTON_MASK_LEFT | MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE)) == 0:
		_dragging_pan = false
	if _dragging_orbit:
		_orbit_yaw -= motion.relative.x * 0.008
		_orbit_pitch = clampf(_orbit_pitch - motion.relative.y * 0.008, -1.5, 1.5)
		_apply_free_camera()
	elif _dragging_pan:
		var preview := _scene.preview()
		var camera := preview.active_camera() if preview != null else null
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


func _build_panel() -> void:
	_show_button = _make_button("SceneKit [H]")
	_show_button.anchor_left = 1.0
	_show_button.anchor_right = 1.0
	_show_button.anchor_top = 0.0
	_show_button.anchor_bottom = 0.0
	_show_button.offset_left = -120.0
	_show_button.offset_right = -12.0
	_show_button.offset_top = 12.0
	_show_button.offset_bottom = 42.0
	_show_button.visible = false
	_show_button.pressed.connect(func(): _set_panel_visible(true))
	add_child(_show_button)

	_panel = PanelContainer.new()
	_panel.mouse_filter = Control.MOUSE_FILTER_STOP
	_panel.anchor_left = 1.0
	_panel.anchor_right = 1.0
	_panel.anchor_top = 0.0
	_panel.anchor_bottom = 1.0
	_panel.offset_left = -(PANEL_WIDTH + 12.0)
	_panel.offset_right = -12.0
	_panel.offset_top = 12.0
	_panel.offset_bottom = -12.0
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.08, 0.09, 0.11, 0.84)
	style.border_color = Color(1.0, 1.0, 1.0, 0.14)
	style.set_border_width_all(1)
	style.set_corner_radius_all(10)
	style.set_content_margin_all(10)
	_panel.add_theme_stylebox_override("panel", style)
	add_child(_panel)

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_panel.add_child(scroll)

	var content := VBoxContainer.new()
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.add_theme_constant_override("separation", 8)
	scroll.add_child(content)

	_build_header_section(content)
	_build_playback_section(content)
	_build_bindings_section(content)
	_build_layers_section(content)


func _build_header_section(content: VBoxContainer) -> void:
	var header := HBoxContainer.new()
	var title := Label.new()
	title.text = String(_scene.name)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.add_theme_font_size_override("font_size", 15)
	header.add_child(title)
	var hide_btn := _make_button("Hide [H]")
	hide_btn.pressed.connect(func(): _set_panel_visible(false))
	header.add_child(hide_btn)
	content.add_child(header)

	_stats_label = Label.new()
	_stats_label.modulate = Color(0.75, 0.82, 0.90)
	_stats_label.add_theme_font_size_override("font_size", 12)
	content.add_child(_stats_label)


func _build_playback_section(content: VBoxContainer) -> void:
	var playback_row := HBoxContainer.new()
	playback_row.add_theme_constant_override("separation", 6)
	_play_button = _make_button("Pause [Space]")
	_play_button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_play_button.pressed.connect(_toggle_play)
	playback_row.add_child(_play_button)
	var restart_btn := _make_button("Restart [R]")
	restart_btn.pressed.connect(_restart_scene)
	playback_row.add_child(restart_btn)
	content.add_child(playback_row)

	var view_row := HBoxContainer.new()
	view_row.add_theme_constant_override("separation", 6)
	_cam_button = _make_button("Scene Cam [C]")
	_cam_button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_cam_button.pressed.connect(_toggle_camera_mode)
	view_row.add_child(_cam_button)
	_frame_button = _make_button("Phone Frame [F]")
	_frame_button.toggle_mode = true
	_frame_button.pressed.connect(_toggle_phone_frame)
	view_row.add_child(_frame_button)
	content.add_child(view_row)

	var speed_row := HBoxContainer.new()
	var speed_label := Label.new()
	speed_label.text = "Speed"
	speed_label.custom_minimum_size.x = 56.0
	speed_row.add_child(speed_label)
	_speed_slider = HSlider.new()
	_speed_slider.focus_mode = Control.FOCUS_NONE
	_speed_slider.min_value = 0.0
	_speed_slider.max_value = 4.0
	_speed_slider.step = 0.05
	_speed_slider.value = _scene.preview_speed
	_speed_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_speed_value = Label.new()
	_speed_value.custom_minimum_size.x = 44.0
	_speed_value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_speed_value.text = "%.2fx" % _scene.preview_speed
	_speed_slider.value_changed.connect(func(v: float):
		_scene.preview_speed = v
		_speed_value.text = "%.2fx" % v)
	speed_row.add_child(_speed_slider)
	speed_row.add_child(_speed_value)
	content.add_child(speed_row)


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
			var fire_btn := _make_button(binding.id)
			fire_btn.pressed.connect(func(): _scene.fire_trigger(binding.id))
			triggers.add_child(fire_btn)
		else:
			if bindings_box == null:
				bindings_box = VBoxContainer.new()
				bindings_box.add_theme_constant_override("separation", 6)
			match binding.kind:
				"bool":
					bindings_box.add_child(_build_bool_row(binding))
				"enum":
					bindings_box.add_child(_build_enum_row(binding))
				_:
					bindings_box.add_child(_build_number_row(binding))

	if triggers != null:
		content.add_child(HSeparator.new())
		var trig_label := Label.new()
		trig_label.text = "Triggers"
		trig_label.modulate = Color(0.85, 0.88, 0.94)
		content.add_child(trig_label)
		content.add_child(triggers)

	if bindings_box != null:
		content.add_child(HSeparator.new())
		var bind_label := Label.new()
		bind_label.text = "Bindings"
		bind_label.modulate = Color(0.85, 0.88, 0.94)
		content.add_child(bind_label)
		content.add_child(bindings_box)


func _build_layers_section(content: VBoxContainer) -> void:
	content.add_child(HSeparator.new())
	var layers_title := Label.new()
	layers_title.text = "State Machine"
	layers_title.modulate = Color(0.85, 0.88, 0.94)
	content.add_child(layers_title)
	_layers_label = Label.new()
	_layers_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_layers_label.modulate = Color(0.68, 0.78, 0.86)
	_layers_label.add_theme_font_size_override("font_size", 11)
	content.add_child(_layers_label)


func _make_button(label_text: String) -> Button:
	var button := Button.new()
	button.text = label_text
	button.focus_mode = Control.FOCUS_NONE
	return button


func _build_number_row(binding: SKBinding) -> Control:
	var wrapper := VBoxContainer.new()
	wrapper.add_theme_constant_override("separation", 2)
	var top := HBoxContainer.new()
	var label := Label.new()
	label.text = binding.id
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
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
	spin.custom_minimum_size.x = 88.0
	spin.value = initial
	top.add_child(spin)
	wrapper.add_child(top)

	var slider := HSlider.new()
	slider.focus_mode = Control.FOCUS_NONE
	slider.min_value = float(cfg.slider_min)
	slider.max_value = float(cfg.slider_max)
	slider.step = float(cfg.step)
	slider.value = clampf(initial, slider.min_value, slider.max_value)
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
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
	row.add_child(label)
	var toggle := CheckButton.new()
	toggle.focus_mode = Control.FOCUS_NONE
	toggle.button_pressed = bool(_scene.preview_values.get(binding.id, binding.default_bool))
	toggle.toggled.connect(func(on: bool): _scene.set_preview_value(binding.id, on))
	row.add_child(toggle)
	_binding_syncs.append(func():
		toggle.set_pressed_no_signal(bool(_scene.preview_values.get(binding.id, binding.default_bool))))
	return row


func _build_enum_row(binding: SKBinding) -> Control:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = binding.id
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	var picker := OptionButton.new()
	picker.focus_mode = Control.FOCUS_NONE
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
	_play_button.text = "Pause [Space]" if _scene.playing else "Play [Space]"
	var preview := _scene.preview()
	_cam_button.text = "Free Cam [C]" if (preview != null and preview.free_camera) else "Scene Cam [C]"
	_speed_slider.set_value_no_signal(_scene.preview_speed)
	_speed_value.text = "%.2fx" % _scene.preview_speed
	for sync_fn in _binding_syncs:
		sync_fn.call()


func _toggle_play() -> void:
	_scene.playing = not _scene.playing
	_play_button.text = "Pause [Space]" if _scene.playing else "Play [Space]"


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
		_cam_button.text = "Scene Cam [C]"
		preview.apply()
	else:
		_enter_free_camera()


func _enter_free_camera() -> void:
	var preview := _scene.preview()
	if preview == null or preview.free_camera:
		return
	_seed_orbit_from_scene_camera()
	preview.free_camera = true
	_cam_button.text = "Free Cam [C]"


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
	_show_button.visible = not show_panel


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
		var shade := Color(0.0, 0.0, 0.0, 0.62)
		if left > 0.0:
			draw_rect(Rect2(0.0, 0.0, left, vp.y), shade)
			draw_rect(Rect2(left + frame_w, 0.0, left, vp.y), shade)
		if top > 0.0:
			draw_rect(Rect2(left, 0.0, frame_w, top), shade)
			draw_rect(Rect2(left, top + frame_h, frame_w, top), shade)
		draw_rect(Rect2(left, top, frame_w, frame_h), Color(1.0, 1.0, 1.0, 0.35), false, 1.5)
