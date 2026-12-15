@tool
extends EditorInspectorPlugin

const PreviewHudScript := preload("res://addons/scenekit/preview/sk_preview_hud.gd")
const ExportDialogScript := preload("res://addons/scenekit/editor/sk_export_dialog.gd")


func _can_handle(object: Object) -> bool:
	return object is SKScene


func _parse_begin(object: Object) -> void:
	var scene := object as SKScene
	if scene == null:
		return
	add_custom_control(_build_panel(scene))


func _build_panel(scene: SKScene) -> Control:
	var scale := EditorInterface.get_editor_scale()
	var margin := MarginContainer.new()
	var pad := int(round(4.0 * scale))
	margin.add_theme_constant_override("margin_left", pad)
	margin.add_theme_constant_override("margin_right", pad)
	margin.add_theme_constant_override("margin_top", pad)
	margin.add_theme_constant_override("margin_bottom", pad * 2)

	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", int(round(6.0 * scale)))
	margin.add_child(root)

	var binding_syncs: Array[Callable] = []
	var state := {"audit_expanded": false}

	var status_label := Label.new()
	status_label.visible = false
	status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART

	var budget_toggle := Button.new()
	budget_toggle.alignment = HORIZONTAL_ALIGNMENT_LEFT
	budget_toggle.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	budget_toggle.clip_text = true

	var budget_body := VBoxContainer.new()
	budget_body.visible = false
	budget_body.add_theme_constant_override("separation", int(round(6.0 * scale)))

	var summary_grid := GridContainer.new()
	summary_grid.columns = 2
	summary_grid.add_theme_constant_override("h_separation", int(round(8.0 * scale)))
	summary_grid.add_theme_constant_override("v_separation", int(round(2.0 * scale)))
	budget_body.add_child(summary_grid)

	var findings_box := VBoxContainer.new()
	findings_box.add_theme_constant_override("separation", int(round(4.0 * scale)))
	budget_body.add_child(findings_box)

	var refresh_audit := func(audit_override: Dictionary = {}):
		if not is_instance_valid(scene):
			return
		var audit: Dictionary = audit_override if not audit_override.is_empty() else SKPerfAudit.audit_scene(scene)
		scene.last_audit = audit
		_render_audit(scene, audit, budget_toggle, summary_grid, findings_box, bool(state.audit_expanded))

	root.add_child(_build_category_banner("SceneKit Preview"))
	root.add_child(_build_action_grid(scene, status_label, refresh_audit, binding_syncs, scale))
	root.add_child(status_label)

	var triggers := _build_triggers_section(scene, scale)
	if triggers != null:
		root.add_child(HSeparator.new())
		root.add_child(triggers)

	var bindings := _build_bindings_section(scene, binding_syncs, scale)
	if bindings != null:
		root.add_child(HSeparator.new())
		root.add_child(bindings)

	root.add_child(HSeparator.new())
	budget_toggle.pressed.connect(func():
		if not is_instance_valid(scene):
			return
		state.audit_expanded = not bool(state.audit_expanded)
		budget_body.visible = bool(state.audit_expanded)
		if bool(state.audit_expanded):
			refresh_audit.call(scene.last_audit)
		else:
			budget_toggle.icon = _editor_icon("GuiTreeArrowRight"))
	root.add_child(budget_toggle)
	root.add_child(budget_body)

	refresh_audit.call(scene.last_audit)
	return margin


func _build_category_banner(title_text: String) -> Control:
	var panel := PanelContainer.new()
	var base := EditorInterface.get_base_control()
	if base != null and base.has_theme_stylebox("bg", "EditorInspectorCategory"):
		panel.add_theme_stylebox_override("panel", base.get_theme_stylebox("bg", "EditorInspectorCategory"))
	var label := Label.new()
	label.text = title_text
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	panel.add_child(label)
	return panel


func _build_action_grid(
	scene: SKScene,
	status_label: Label,
	refresh_audit: Callable,
	binding_syncs: Array[Callable],
	scale: float,
) -> GridContainer:
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", int(round(4.0 * scale)))
	grid.add_theme_constant_override("v_separation", int(round(4.0 * scale)))

	var run_btn := _make_action_button("Run Preview", "PlayScene")
	run_btn.tooltip_text = "Launch full runtime preview window (F6)"
	run_btn.pressed.connect(func(): EditorInterface.play_current_scene())
	grid.add_child(run_btn)

	var play_btn := _make_action_button("Pause" if scene.playing else "Play", "Pause" if scene.playing else "Play")
	play_btn.toggle_mode = true
	play_btn.button_pressed = scene.playing
	play_btn.tooltip_text = "Toggle in-editor preview playback"
	play_btn.pressed.connect(func():
		if not is_instance_valid(scene):
			return
		scene.playing = not scene.playing
		play_btn.set_pressed_no_signal(scene.playing)
		play_btn.text = "Pause" if scene.playing else "Play"
		play_btn.icon = _editor_icon("Pause" if scene.playing else "Play"))
	grid.add_child(play_btn)

	var restart_btn := _make_action_button("Restart", "Reload")
	restart_btn.tooltip_text = "Reset preview simulation and bindings"
	restart_btn.pressed.connect(func():
		if not is_instance_valid(scene):
			return
		scene.playing = false
		play_btn.set_pressed_no_signal(false)
		play_btn.text = "Play"
		play_btn.icon = _editor_icon("Play")
		scene.restart_preview()
		for sync_fn in binding_syncs:
			sync_fn.call())
	grid.add_child(restart_btn)

	var cam_btn := _make_action_button("Align Camera", "Camera3D")
	cam_btn.tooltip_text = "Align 3D editor viewport with active camera"
	cam_btn.pressed.connect(func(): _align_editor_camera(scene))
	grid.add_child(cam_btn)

	var export_btn := _make_action_button("Export", "Save")
	export_btn.tooltip_text = "Export scene bundle asynchronously"
	export_btn.pressed.connect(func():
		if not is_instance_valid(scene):
			return
		var host: Node = EditorInterface.get_base_control()
		if host == null:
			return
		export_btn.disabled = true
		var on_finished := func(report: Dictionary):
			if is_instance_valid(export_btn):
				export_btn.disabled = false
			var cancelled := bool(report.get("cancelled", false))
			var warn_list: PackedStringArray = report.get("warnings", PackedStringArray())
			var audit_data: Dictionary = report.get("audit", {})
			if not cancelled:
				if is_instance_valid(scene) and not audit_data.is_empty():
					scene.last_audit = audit_data
				for warning in warn_list:
					push_warning("SceneKit: " + warning)
			if not is_instance_valid(status_label):
				return
			if cancelled:
				status_label.text = "Export cancelled"
				status_label.add_theme_color_override("font_color", _editor_color("warning_color", Color(1.0, 0.8, 0.35)))
				status_label.visible = true
				return
			var ok := bool(report.get("ok", false))
			var elapsed := float(report.get("elapsed_sec", 0.0))
			if ok:
				status_label.text = "Exported in %.1fs -> %s (%d warnings)" % [elapsed, String(report.get("dir", "")), warn_list.size()]
			else:
				status_label.text = "Export failed -> %s" % String(report.get("dir", ""))
			status_label.add_theme_color_override("font_color", _editor_color("success_color" if ok else "error_color", Color.WHITE))
			status_label.visible = true
			if is_instance_valid(scene):
				refresh_audit.call(audit_data)
		ExportDialogScript.open(host, scene, "", true, scale, on_finished))
	grid.add_child(export_btn)

	var perf_btn := _make_action_button("Check Perf", "StatusWarning")
	perf_btn.tooltip_text = "Re-run mobile performance audit"
	perf_btn.pressed.connect(func():
		if not is_instance_valid(scene):
			return
		refresh_audit.call()
		scene.refresh_configuration_warnings())
	grid.add_child(perf_btn)

	return grid


func _build_triggers_section(scene: SKScene, scale: float) -> Control:
	var grid: GridContainer = null
	for binding in scene.bindings:
		if binding == null or binding.id == "" or binding.kind != "trigger":
			continue
		if grid == null:
			grid = GridContainer.new()
			grid.columns = 2
			grid.add_theme_constant_override("h_separation", int(round(4.0 * scale)))
			grid.add_theme_constant_override("v_separation", int(round(4.0 * scale)))
		var fire_btn := _make_action_button(binding.id, "Play")
		fire_btn.tooltip_text = "Fire trigger " + binding.id
		var binding_id := binding.id
		fire_btn.pressed.connect(func():
			if is_instance_valid(scene):
				scene.fire_trigger(binding_id))
		grid.add_child(fire_btn)
	if grid == null:
		return null
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", int(round(4.0 * scale)))
	var title := Label.new()
	title.text = "Triggers"
	title.add_theme_color_override("font_color", _editor_color("property_color", Color(0.75, 0.75, 0.75)))
	box.add_child(title)
	box.add_child(grid)
	return box


func _build_bindings_section(scene: SKScene, binding_syncs: Array[Callable], scale: float) -> Control:
	var rows: VBoxContainer = null
	for binding in scene.bindings:
		if binding == null or binding.id == "" or binding.kind == "trigger":
			continue
		if rows == null:
			rows = VBoxContainer.new()
			rows.add_theme_constant_override("separation", int(round(4.0 * scale)))
		match binding.kind:
			"bool":
				rows.add_child(_bool_row(scene, binding, binding_syncs))
			"enum":
				rows.add_child(_enum_row(scene, binding, binding_syncs))
			_:
				rows.add_child(_number_row(scene, binding, binding_syncs))
	if rows == null:
		return null

	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", int(round(4.0 * scale)))

	var header := HBoxContainer.new()
	var title := Label.new()
	title.text = "Bindings"
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title.add_theme_color_override("font_color", _editor_color("property_color", Color(0.75, 0.75, 0.75)))
	header.add_child(title)

	var reset_btn := Button.new()
	reset_btn.text = "Reset"
	reset_btn.icon = _editor_icon("Reload")
	reset_btn.flat = true
	reset_btn.tooltip_text = "Reset all preview bindings to default values"
	reset_btn.pressed.connect(func():
		if not is_instance_valid(scene):
			return
		for binding in scene.bindings:
			if binding == null or binding.id == "" or binding.kind == "trigger":
				continue
			scene.set_preview_value(binding.id, binding.initial_value())
		for sync_fn in binding_syncs:
			sync_fn.call())
	header.add_child(reset_btn)

	box.add_child(header)
	box.add_child(rows)
	return box


func _make_property_row(label_text: String, editor_control: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = label_text
	label.clip_text = true
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.size_flags_stretch_ratio = 0.85
	label.add_theme_color_override("font_color", _editor_color("property_color", Color(0.8, 0.8, 0.8)))
	row.add_child(label)

	editor_control.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	editor_control.size_flags_stretch_ratio = 1.0
	row.add_child(editor_control)
	return row


func _number_row(scene: SKScene, binding: SKBinding, binding_syncs: Array[Callable]) -> Control:
	var initial := float(scene.preview_values.get(binding.id, binding.default_number))
	var cfg: Dictionary = PreviewHudScript.resolve_number_range(binding, initial)
	var has_range := bool(cfg.has_range)
	var binding_id := binding.id

	var slider := EditorSpinSlider.new()
	slider.min_value = float(cfg.slider_min)
	slider.max_value = float(cfg.slider_max)
	slider.step = 0.001
	slider.allow_greater = not has_range
	slider.allow_lesser = not has_range
	slider.value = initial

	var updating := [false]
	slider.value_changed.connect(func(value: float):
		if updating[0] or not is_instance_valid(scene):
			return
		scene.set_preview_value(binding_id, value))

	binding_syncs.append(func():
		if not is_instance_valid(scene) or not is_instance_valid(slider):
			return
		updating[0] = true
		slider.value = float(scene.preview_values.get(binding_id, binding.default_number))
		updating[0] = false)
	return _make_property_row(binding_id, slider)


func _bool_row(scene: SKScene, binding: SKBinding, binding_syncs: Array[Callable]) -> Control:
	var binding_id := binding.id
	var check := CheckBox.new()
	check.text = "On"
	check.button_pressed = bool(scene.preview_values.get(binding_id, binding.default_bool))
	check.toggled.connect(func(on: bool):
		if is_instance_valid(scene):
			scene.set_preview_value(binding_id, on))

	binding_syncs.append(func():
		if not is_instance_valid(scene) or not is_instance_valid(check):
			return
		check.set_pressed_no_signal(bool(scene.preview_values.get(binding_id, binding.default_bool))))
	return _make_property_row(binding_id, check)


func _enum_row(scene: SKScene, binding: SKBinding, binding_syncs: Array[Callable]) -> Control:
	var binding_id := binding.id
	var picker := OptionButton.new()
	picker.clip_text = true
	for option in binding.options:
		picker.add_item(option)
	picker.disabled = binding.options.is_empty()
	var current := String(scene.preview_values.get(binding_id, binding.initial_value()))
	var at := Array(binding.options).find(current)
	if at >= 0 and at < picker.item_count:
		picker.select(at)
	picker.item_selected.connect(func(i: int):
		if is_instance_valid(scene) and i >= 0 and i < binding.options.size():
			scene.set_preview_value(binding_id, binding.options[i]))

	binding_syncs.append(func():
		if not is_instance_valid(scene) or not is_instance_valid(picker):
			return
		var cur := String(scene.preview_values.get(binding_id, binding.initial_value()))
		var idx := Array(binding.options).find(cur)
		if idx >= 0 and idx < picker.item_count:
			picker.select(idx))
	return _make_property_row(binding_id, picker)


func _update_budget_toggle(budget_toggle: Button, audit: Dictionary, expanded: bool) -> void:
	budget_toggle.icon = _editor_icon("GuiTreeArrowDown" if expanded else "GuiTreeArrowRight")
	var findings: Array = audit.get("findings", [])
	var high_count := 0
	var med_count := 0
	for entry in findings:
		var sev := String(entry.get("severity", SKPerfAudit.SEVERITY_LOW))
		if sev == SKPerfAudit.SEVERITY_HIGH:
			high_count += 1
		elif sev == SKPerfAudit.SEVERITY_MED:
			med_count += 1
	if findings.is_empty():
		budget_toggle.text = "Mobile Budget  —  Clean"
		budget_toggle.remove_theme_color_override("font_color")
	elif high_count > 0:
		budget_toggle.text = "Mobile Budget  —  %d high, %d total" % [high_count, findings.size()]
		budget_toggle.add_theme_color_override("font_color", _editor_color("error_color", Color(1.0, 0.45, 0.38)))
	elif med_count > 0:
		budget_toggle.text = "Mobile Budget  —  %d warnings" % findings.size()
		budget_toggle.add_theme_color_override("font_color", _editor_color("warning_color", Color(1.0, 0.8, 0.35)))
	else:
		budget_toggle.text = "Mobile Budget  —  %d notes" % findings.size()
		budget_toggle.remove_theme_color_override("font_color")


func _render_audit(
	scene: SKScene,
	audit: Dictionary,
	budget_toggle: Button,
	summary_grid: GridContainer,
	list_box: VBoxContainer,
	expanded: bool,
) -> void:
	_update_budget_toggle(budget_toggle, audit, expanded)
	for child in summary_grid.get_children():
		summary_grid.remove_child(child)
		child.queue_free()
	for child in list_box.get_children():
		list_box.remove_child(child)
		child.queue_free()

	var summary: Dictionary = audit.get("summary", {})
	_add_summary_row(summary_grid, "Static tris", _format_count(int(summary.get("static_tris", 0))))
	_add_summary_row(summary_grid, "Cloner tris", _format_count(int(summary.get("cloner_tris", 0))))
	var gpu_inst := int(summary.get("gpu_instances", 0))
	var cpu_inst := int(summary.get("cpu_instances", 0))
	if gpu_inst > 0 or cpu_inst > 0:
		_add_summary_row(summary_grid, "Instances", "%s GPU / %s CPU" % [_format_count(gpu_inst), _format_count(cpu_inst)])
	_add_summary_row(summary_grid, "Dynamic lights", str(int(summary.get("light_count", 0))))
	var astc_mb := float(summary.get("est_astc_bytes", 0)) / (1024.0 * 1024.0)
	_add_summary_row(summary_grid, "ASTC textures", "~%.1f MB (%d)" % [astc_mb, int(summary.get("texture_count", 0))])
	var octaves := int(summary.get("max_frag_octaves", 0))
	if octaves > 0:
		_add_summary_row(summary_grid, "Max frag noise", "%d oct" % octaves)

	var findings: Array = audit.get("findings", [])
	if findings.is_empty():
		var ok := Label.new()
		ok.text = "No mobile performance warnings."
		ok.add_theme_color_override("font_color", _editor_color("success_color", Color(0.55, 0.85, 0.55)))
		list_box.add_child(ok)
		return

	list_box.add_child(HSeparator.new())
	for entry in findings:
		var severity := String(entry.get("severity", SKPerfAudit.SEVERITY_LOW))
		var message := String(entry.get("message", ""))
		var hint := String(entry.get("hint", ""))

		var row := HBoxContainer.new()
		var icon_rect := TextureRect.new()
		icon_rect.texture = _editor_icon("StatusError" if severity == SKPerfAudit.SEVERITY_HIGH else "StatusWarning")
		icon_rect.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
		icon_rect.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		row.add_child(icon_rect)

		var text := Label.new()
		text.text = message
		text.tooltip_text = hint
		text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		text.add_theme_color_override("font_color", _severity_color(severity))
		row.add_child(text)

		var target: Variant = entry.get("node")
		if is_instance_valid(target) and target is Node and target != scene and (target as Node).is_inside_tree():
			var node_target := target as Node
			var jump := Button.new()
			jump.text = String(node_target.name)
			jump.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			jump.tooltip_text = "Select %s\n%s" % [node_target.name, hint]
			jump.pressed.connect(func():
				if is_instance_valid(node_target) and node_target.is_inside_tree():
					EditorInterface.edit_node(node_target))
			row.add_child(jump)

		list_box.add_child(row)


func _add_summary_row(grid: GridContainer, label_text: String, value_text: String) -> void:
	var k := Label.new()
	k.text = label_text
	k.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	k.add_theme_color_override("font_color", _editor_color("property_color", Color(0.75, 0.75, 0.75)))
	var v := Label.new()
	v.text = value_text
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	grid.add_child(k)
	grid.add_child(v)


func _make_action_button(label_text: String, icon_name: String) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.icon = _editor_icon(icon_name)
	btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn.clip_text = true
	return btn


func _editor_icon(icon_name: String) -> Texture2D:
	var base := EditorInterface.get_base_control()
	if base != null and base.has_theme_icon(icon_name, "EditorIcons"):
		return base.get_theme_icon(icon_name, "EditorIcons")
	return null


func _editor_color(color_name: String, fallback: Color) -> Color:
	var base := EditorInterface.get_base_control()
	if base != null and base.has_theme_color(color_name, "Editor"):
		return base.get_theme_color(color_name, "Editor")
	return fallback


func _severity_color(severity: String) -> Color:
	match severity:
		SKPerfAudit.SEVERITY_HIGH:
			return _editor_color("error_color", Color(1.0, 0.45, 0.38))
		SKPerfAudit.SEVERITY_MED:
			return _editor_color("warning_color", Color(1.0, 0.8, 0.35))
		_:
			return _editor_color("accent_color", Color(0.68, 0.8, 0.95))


func _align_editor_camera(scene: SKScene) -> void:
	if not is_instance_valid(scene) or not scene.is_inside_tree():
		return
	var viewport := EditorInterface.get_editor_viewport_3d(0)
	if viewport == null:
		return
	var editor_cam := viewport.get_camera_3d()
	if editor_cam == null:
		return
	var preview := scene.preview()
	var xf := Transform3D.IDENTITY
	if preview != null and preview.has_scene_camera():
		xf = scene.global_transform * preview.scene_camera_transform()
	else:
		var cam_node := scene.get_node_or_null(scene.active_camera) as Camera3D
		if cam_node == null:
			return
		xf = cam_node.global_transform
	editor_cam.global_transform = xf


static func _format_count(count: int) -> String:
	if count >= 1000:
		return "%.1fk" % (count / 1000.0)
	return str(count)
