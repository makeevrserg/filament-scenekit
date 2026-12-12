@tool
extends EditorInspectorPlugin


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
	var export_button := Button.new()
	export_button.text = "Export"
	var status := Label.new()
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	export_button.pressed.connect(func():
		var report := scene.export_now()
		status.text = "%s -> %s\nwarnings: %d" % ["ok" if report.ok else "FAILED", report.dir, report.warnings.size()]
		for warning in report.warnings:
			push_warning("SceneKit: " + warning))
	row.add_child(export_button)
	box.add_child(row)
	box.add_child(status)
	var triggers := HBoxContainer.new()
	for binding in scene.bindings:
		if binding == null or binding.id == "":
			continue
		match binding.kind:
			"trigger":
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
	if triggers.get_child_count() > 0:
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
	var spin := SpinBox.new()
	spin.step = 0.001
	spin.allow_greater = true
	spin.allow_lesser = true
	if binding.maximum > binding.minimum:
		spin.min_value = binding.minimum
		spin.max_value = binding.maximum
	else:
		spin.min_value = -1000000.0
		spin.max_value = 1000000.0
	spin.value = float(scene.preview_values.get(binding.id, binding.default_number))
	spin.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	spin.value_changed.connect(func(value: float): scene.set_preview_value(binding.id, value))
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
