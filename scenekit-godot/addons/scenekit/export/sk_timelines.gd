@tool
class_name SKTimelines
extends RefCounted

const COMPONENTS := {"x": 0, "y": 1, "z": 2, "r": 0, "g": 1, "b": 2, "a": 3}

var clip_ids := {}
var durations := {}

var _exporter: SKExporter


func build(exporter: SKExporter, player: AnimationPlayer) -> Array:
	_exporter = exporter
	clip_ids.clear()
	durations.clear()
	var out := []
	if player == null:
		return out
	var base := player.get_node_or_null(player.root_node)
	if base == null:
		base = player.get_parent()
	var used := {}
	for clip in player.get_animation_list():
		if String(clip) == "RESET":
			continue
		var animation := player.get_animation(clip)
		var id := SKUtil.id_safe(String(clip))
		while used.has(id):
			id += "_"
		used[id] = true
		clip_ids[String(clip)] = id
		durations[id] = animation.length
		out.append(_timeline(base, animation, id, String(clip)))
	return out


func _timeline(base: Node, animation: Animation, id: String, clip_name: String) -> Dictionary:
	var grouped := {}
	var order := []
	var combos := {}
	for track in animation.get_track_count():
		if not animation.track_is_enabled(track):
			continue
		var mapped := _map(base, animation.track_get_path(track))
		if mapped.is_empty():
			continue
		if mapped.get("combine", false):
			var combo_key := "%s|%s" % [mapped.target, mapped.property]
			if not combos.has(combo_key):
				combos[combo_key] = {"mapped": mapped, "tracks": {}}
			combos[combo_key].tracks[mapped.component] = track
			continue
		var channel := _channel(animation, track, mapped)
		if channel.is_empty():
			continue
		if not grouped.has(mapped.target):
			grouped[mapped.target] = []
			order.append(mapped.target)
		grouped[mapped.target].append(channel)
	for combo_key in combos:
		var combo: Dictionary = combos[combo_key]
		var merged := _vec3_channel(animation, combo.mapped, combo.tracks)
		if merged.is_empty():
			continue
		var combo_target: String = combo.mapped.target
		if not grouped.has(combo_target):
			grouped[combo_target] = []
			order.append(combo_target)
		grouped[combo_target].append(merged)
	var keyed := []
	for target in order:
		keyed.append({"target": target, "channels": grouped[target]})
	var loop := "oneShot"
	if animation.loop_mode == Animation.LOOP_LINEAR:
		loop = "loop"
	elif animation.loop_mode == Animation.LOOP_PINGPONG:
		loop = "pingPong"
	return {"id": id, "uuid": SKUtil.uuid_from("timeline/" + id), "name": clip_name, "fps": 30, "duration": animation.length, "loopMode": loop, "keyedObjects": keyed}


func _channel(animation: Animation, track: int, mapped: Dictionary) -> Dictionary:
	var type := animation.track_get_type(track)
	var scale: float = mapped.get("scale", 1.0)
	var keys := []
	var kind := "number"
	if type == Animation.TYPE_BEZIER:
		for key in animation.track_get_key_count(track):
			var value := animation.bezier_track_get_key_value(track, key) * scale
			var handle_in := animation.bezier_track_get_key_in_handle(track, key)
			var handle_out := animation.bezier_track_get_key_out_handle(track, key)
			keys.append({
				"time": animation.track_get_key_time(track, key),
				"value": {"kind": "number", "value": value},
				"interpolation": "spline",
				"tangentMode": "custom",
				"tangentIn": {"dt": handle_in.x, "dv": handle_in.y * scale},
				"tangentOut": {"dt": handle_out.x, "dv": handle_out.y * scale},
			})
	elif type == Animation.TYPE_VALUE:
		var interpolation := "spline"
		match animation.track_get_interpolation_type(track):
			Animation.INTERPOLATION_NEAREST:
				interpolation = "step"
			Animation.INTERPOLATION_LINEAR, Animation.INTERPOLATION_LINEAR_ANGLE:
				interpolation = "linear"
		if animation.value_track_get_update_mode(track) == Animation.UPDATE_DISCRETE:
			interpolation = "step"
		for key in animation.track_get_key_count(track):
			var raw: Variant = animation.track_get_key_value(track, key)
			var converted := _value(raw, scale)
			if converted.is_empty():
				_exporter.warnings.append("track %s: unsupported value type %d" % [animation.track_get_path(track), typeof(raw)])
				return {}
			kind = converted.kind
			var step := interpolation if kind != "bool" else "step"
			keys.append({"time": animation.track_get_key_time(track, key), "value": converted, "interpolation": step})
	else:
		_exporter.warnings.append("track %s: type %d is not exported (use value or bezier tracks)" % [animation.track_get_path(track), type])
		return {}
	if keys.is_empty():
		return {}
	return {"property": mapped.property, "valueKind": kind, "keyframes": keys}


func _vec3_channel(animation: Animation, mapped: Dictionary, tracks: Dictionary) -> Dictionary:
	var times: Array[float] = []
	var all_linear := true
	for comp in tracks:
		var track: int = tracks[comp]
		var type := animation.track_get_type(track)
		if type != Animation.TYPE_BEZIER and type != Animation.TYPE_VALUE:
			_exporter.warnings.append("track %s: only bezier or float value tracks can drive a vec3 component" % animation.track_get_path(track))
			return {}
		if type == Animation.TYPE_BEZIER or animation.track_get_interpolation_type(track) != Animation.INTERPOLATION_LINEAR:
			all_linear = false
		for key in animation.track_get_key_count(track):
			var time := animation.track_get_key_time(track, key)
			var known := false
			for existing in times:
				if absf(existing - time) < 0.00001:
					known = true
			if not known:
				times.append(time)
	times.sort()
	var base: Vector3 = mapped.base
	var keys := []
	for time in times:
		var value := [base.x, base.y, base.z]
		var handles := {}
		for comp in tracks:
			var track: int = tracks[comp]
			var at := animation.track_find_key(track, time, Animation.FIND_MODE_APPROX)
			if animation.track_get_type(track) == Animation.TYPE_BEZIER:
				if at >= 0:
					value[comp] = animation.bezier_track_get_key_value(track, at)
					handles[comp] = [animation.bezier_track_get_key_in_handle(track, at), animation.bezier_track_get_key_out_handle(track, at)]
				else:
					value[comp] = animation.bezier_track_interpolate(track, time)
			else:
				value[comp] = float(animation.value_track_interpolate(track, time))
		var dt := [0.0, 0.0]
		var dv := [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]
		for side in 2:
			for comp in handles:
				var handle: Vector2 = handles[comp][side]
				if is_zero_approx(dt[side]) and not is_zero_approx(handle.x):
					dt[side] = handle.x
			for comp in handles:
				var handle: Vector2 = handles[comp][side]
				if not is_zero_approx(handle.x) and not is_zero_approx(dt[side]):
					dv[side][comp] = handle.y * dt[side] / handle.x
		var key := {"time": time, "value": {"kind": "vec3", "value": value}, "interpolation": "linear" if all_linear else "spline"}
		if not is_zero_approx(dt[0]) or not is_zero_approx(dt[1]):
			key["tangentMode"] = "custom"
			if not is_zero_approx(dt[0]):
				key["tangentIn"] = {"dt": dt[0], "dv": dv[0]}
			if not is_zero_approx(dt[1]):
				key["tangentOut"] = {"dt": dt[1], "dv": dv[1]}
		keys.append(key)
	return {"property": mapped.property, "valueKind": "vec3", "keyframes": keys}


func _value(raw: Variant, scale: float) -> Dictionary:
	match typeof(raw):
		TYPE_FLOAT, TYPE_INT:
			return {"kind": "number", "value": float(raw) * scale}
		TYPE_BOOL:
			return {"kind": "bool", "value": raw}
		TYPE_VECTOR3:
			return {"kind": "vec3", "value": [raw.x, raw.y, raw.z]}
		TYPE_COLOR:
			return {"kind": "color", "value": {"r": raw.r, "g": raw.g, "b": raw.b}}
	return {}


func _map(base: Node, path: NodePath) -> Dictionary:
	var names := String(path.get_concatenated_names())
	var node: Node = base if names == "" else base.get_node_or_null(NodePath(names))
	if node == null:
		_exporter.warnings.append("track %s: node not found" % path)
		return {}
	var subs: Array = []
	if path.get_subname_count() > 0:
		subs = Array(String(path.get_concatenated_subnames()).split(":"))
	if subs.is_empty():
		_exporter.warnings.append("track %s: no property" % path)
		return {}
	var component := -1
	if subs.size() >= 2 and COMPONENTS.has(subs[subs.size() - 1]) and not (subs[0] == "material" and subs.size() == 2):
		component = COMPONENTS[subs[subs.size() - 1]]
		subs.remove_at(subs.size() - 1)
	var mapped := _map_property(node, subs, component)
	if mapped.is_empty():
		_exporter.warnings.append("track %s: property is not exported" % path)
	return mapped


func _with_component(property: String, component: int) -> String:
	return property if component < 0 else "%s/%d" % [property, component]


func _map_property(node: Node, subs: Array, component: int) -> Dictionary:
	var head: String = subs[0]
	var kind := _exporter.kind_of(node)
	if node == _exporter.root_node():
		if head == "render" and subs.size() >= 2:
			return {"target": "/render_settings", "property": SKUtil.snake_path(_with_component("/".join(subs.slice(1)), component))}
		var scene := node as SKScene
		if scene != null:
			var material: SKMaterial = null
			var rest := subs.slice(1)
			if head == "materials" and subs.size() >= 3:
				var selector := String(subs[1])
				if selector.is_valid_int() and selector.to_int() >= 0 and selector.to_int() < scene.materials.size():
					material = scene.materials[selector.to_int()]
				rest = subs.slice(2)
			elif head.begins_with("material_") or head.begins_with("material/"):
				material = scene.get(head) as SKMaterial
			if material != null:
				return _map_material(material, rest, component)
		return {}
	if kind == "":
		return {}
	if head in ["position", "rotation", "scale", "visible"]:
		var property := {"position": "translation"}.get(head, head) as String
		if component >= 0:
			property = "%s.%s" % [property, "xyz"[component]]
		return {"target": "/node/" + _exporter.uid_of(node), "property": property}
	match kind:
		"mesh":
			return _map_mesh(node as SKMesh, subs, component)
		"effector", "field", "cloner", "deformer":
			return _map_block(node as SKBlock, kind, subs, component)
		"light":
			return {"target": "/lights/" + _exporter.id_of(node), "property": _with_component(head, component)}
		"camera":
			var scale := 1.0
			var property := head
			if head == "fov":
				property = "yfov"
				scale = PI / 180.0
			return {"target": "/cameras/" + _exporter.id_of(node), "property": _with_component(property, component), "scale": scale}
		"lsystem":
			return {"target": "/generators/" + _exporter.id_of(node), "property": _with_component("/".join(subs), component)}
	return {}


func _map_block(node: SKBlock, kind: String, subs: Array, component: int) -> Dictionary:
	var head: String = subs[0]
	var prefix := {"effector": "/effectors/", "field": "/fields/", "cloner": "/generators/", "deformer": "/deformers/"}[kind] as String
	var property := head
	if kind == "field" and head == "remap" and subs.size() >= 2:
		property = "remap/" + "/".join(subs.slice(1))
	else:
		var schema := node.param_schema()
		if schema != null and schema.index.has(head):
			property = schema.index[head].path
	return {"target": prefix + _exporter.id_of(node), "property": _with_component(property, component)}


func _map_mesh(node: SKMesh, subs: Array, component: int) -> Dictionary:
	var head: String = subs[0]
	if head == "datablock" and subs.size() >= 2 and node.datablock != null:
		return {"target": "/datablocks/" + node.datablock.uid, "property": _with_component("procedural/" + "/".join(subs.slice(1)), component)}
	if head == "material" and subs.size() >= 2 and node.material != null:
		return _map_material(node.material, subs.slice(1), component)
	return {}


func _map_material(material: SKMaterial, rest: Array, component: int) -> Dictionary:
	if rest.is_empty() or not _exporter.has_material(material):
		return {}
	var property: String = "/".join(rest)
	if rest[0] == "nodes" and rest.size() >= 3 and String(rest[1]).is_valid_int():
		var index := int(rest[1])
		if index < 0 or index >= material.nodes.size() or material.nodes[index] == null:
			return {}
		var input := "/".join(rest.slice(2))
		if not input.begins_with("inputs/"):
			input = "inputs/" + input
		property = "nodes/%s/%s" % [material.nodes[index].id, input]
	var out := {"target": "/materialOverrides/" + _exporter.material_id(material), "property": property}
	if component >= 0:
		var base: Variant = material.get(property)
		if not base is Vector3 or component > 2:
			_exporter.warnings.append("material component tracks only work on vec3 inputs (%s)" % property)
			return {}
		out["component"] = component
		out["combine"] = true
		out["base"] = base
	return out
