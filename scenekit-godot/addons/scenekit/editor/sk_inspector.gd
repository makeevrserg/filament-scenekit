@tool
extends EditorInspectorPlugin

const PreviewHudScript := preload("res://addons/scenekit/preview/sk_preview_hud.gd")


func _can_handle(object: Object) -> bool:
	return object is SKScene


func _parse_begin(object: Object) -> void:
	var scene := object as SKScene
	var box := VBoxContainer.new()
	var title := Label.new()
	title.text = "SceneKit preview"
	box.add_child(title)
	var row := HBoxContainer.new()
	var play := Button.new()
	play.text = "Pause" if scene.playing else "Play"
	play.pressed.connect(func():
		scene.playing = not scene.playing
		play.text = "Pause" if scene.playing else "Play")
	row.add_child(play)
	var restart := Button.new()
	restart.text = "Restart"
	restart.pressed.connect(func():
		scene.playing = false
		play.text = "Play"
		scene.restart_preview())
	row.add_child(restart)
	var cam_view := Button.new()
	cam_view.text = "Camera"
	cam_view.tooltip_text = "Align 3D editor viewport with active camera"
	cam_view.pressed.connect(func(): _align_editor_camera(scene))
	row.add_child(cam_view)
	var export_button := Button.new()
	export_button.text = "Export"
	var status := Label.new()
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var budget_summary := Label.new()
	budget_summary.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var findings_box := VBoxContainer.new()
	var refresh_audit := func(audit_override := {}):
		var audit: Dictionary = audit_override if not audit_override.is_empty() else SKPerfAudit.audit_scene(scene)
		scene.last_audit = audit
		_render_audit(scene, audit, budget_summary, findings_box)
	var check_button := Button.new()
	check_button.text = "Check perf"
	check_button.pressed.connect(func():
		refresh_audit.call()
		scene.refresh_configuration_warnings())
	export_button.pressed.connect(func():
		var report := scene.export_now()
		status.text = "%s -> %s\nwarnings: %d" % ["ok" if report.ok else "FAILED", report.dir, report.warnings.size()]
		refresh_audit.call(report.get("audit", {}))
		for warning in report.warnings:
			push_warning("SceneKit: " + warning))
	row.add_child(export_button)
	row.add_child(check_button)
	box.add_child(row)
	box.add_child(status)
	var budget_title := Label.new()
	budget_title.text = "Mobile budget"
	box.add_child(budget_title)
	box.add_child(budget_summary)
	box.add_child(findings_box)
	refresh_audit.call(scene.last_audit)
	var triggers: HBoxContainer = null
	for binding in scene.bindings:
		if binding == null or binding.id == "":
			continue
		match binding.kind:
			"trigger":
				if triggers == null:
					triggers = HBoxContainer.new()
				var fire := Button.new()
				fire.text = binding.id
				fire.tooltip_text = "Fire trigger " + binding.id
				fire.pressed.connect(func(): scene.fire_trigger(binding.id))
				triggers.add_child(fire)
			"bool":
				box.add_child(_bool_row(scene, binding))
			"enum":
				box.add_child(_enum_row(scene, binding))
			_:
				box.add_child(_number_row(scene, binding))
	if triggers != null:
		var label := Label.new()
		label.text = "Triggers"
		box.add_child(label)
		box.add_child(triggers)
	add_custom_control(box)


func _row(binding: SKBinding) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = binding.id
	label.custom_minimum_size.x = 120
	row.add_child(label)
	return row


func _number_row(scene: SKScene, binding: SKBinding) -> Control:
	var row := _row(binding)
	var initial := float(scene.preview_values.get(binding.id, binding.default_number))
	var cfg: Dictionary = PreviewHudScript.resolve_number_range(binding, initial)
	var has_range := bool(cfg.has_range)
	var slider := HSlider.new()
	slider.min_value = float(cfg.slider_min)
	slider.max_value = float(cfg.slider_max)
	slider.step = float(cfg.step)
	slider.value = clampf(initial, slider.min_value, slider.max_value)
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var spin := SpinBox.new()
	spin.step = 0.001
	spin.allow_greater = not has_range
	spin.allow_lesser = not has_range
	spin.min_value = float(cfg.spin_min)
	spin.max_value = float(cfg.spin_max)
	spin.value = initial
	spin.custom_minimum_size.x = 76.0
	var updating := [false]
	slider.value_changed.connect(func(value: float):
		if updating[0]:
			return
		updating[0] = true
		spin.value = value
		scene.set_preview_value(binding.id, value)
		updating[0] = false)
	spin.value_changed.connect(func(value: float):
		if updating[0]:
			return
		updating[0] = true
		slider.value = clampf(value, slider.min_value, slider.max_value)
		scene.set_preview_value(binding.id, value)
		updating[0] = false)
	row.add_child(slider)
	row.add_child(spin)
	return row


func _bool_row(scene: SKScene, binding: SKBinding) -> Control:
	var row := _row(binding)
	var check := CheckBox.new()
	check.button_pressed = bool(scene.preview_values.get(binding.id, binding.default_bool))
	check.toggled.connect(func(on: bool): scene.set_preview_value(binding.id, on))
	row.add_child(check)
	return row


func _enum_row(scene: SKScene, binding: SKBinding) -> Control:
	var row := _row(binding)
	var picker := OptionButton.new()
	for option in binding.options:
		picker.add_item(option)
	var current := String(scene.preview_values.get(binding.id, binding.initial_value()))
	var at := Array(binding.options).find(current)
	if at >= 0:
		picker.select(at)
	picker.item_selected.connect(func(i: int): scene.set_preview_value(binding.id, binding.options[i]))
	row.add_child(picker)
	return row


func _render_audit(scene: SKScene, audit: Dictionary, summary_label: Label, list_box: VBoxContainer) -> void:
	for child in list_box.get_children():
		list_box.remove_child(child)
		child.queue_free()
	summary_label.text = SKPerfAudit.format_summary(audit.get("summary", {}))
	var findings: Array = audit.get("findings", [])
	if findings.is_empty():
		var ok := Label.new()
		ok.text = "No mobile performance warnings."
		ok.modulate = Color(0.55, 0.85, 0.55)
		list_box.add_child(ok)
		return
	for entry in findings:
		var item := HBoxContainer.new()
		var severity := String(entry.get("severity", SKPerfAudit.SEVERITY_LOW))
		var message := String(entry.get("message", ""))
		var hint := String(entry.get("hint", ""))
		var text := Label.new()
		text.text = "[%s] %s" % [severity, message]
		text.tooltip_text = hint
		text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		text.modulate = _severity_color(severity)
		item.add_child(text)
		var target = entry.get("node")
		if is_instance_valid(target) and target is Node and target != scene and (target as Node).is_inside_tree():
			var jump := Button.new()
			jump.text = String((target as Node).name)
			jump.tooltip_text = "Select %s\n%s" % [(target as Node).name, hint]
			jump.pressed.connect(func():
				if is_instance_valid(target) and (target as Node).is_inside_tree():
					EditorInterface.edit_node(target as Node))
			item.add_child(jump)
		list_box.add_child(item)


func _severity_color(severity: String) -> Color:
	match severity:
		SKPerfAudit.SEVERITY_HIGH:
			return Color(1.0, 0.45, 0.38)
		SKPerfAudit.SEVERITY_MED:
			return Color(1.0, 0.8, 0.35)
		_:
			return Color(0.68, 0.8, 0.95)


func _align_editor_camera(scene: SKScene) -> void:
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
