@tool
class_name SKPerfAudit
extends RefCounted

const SEVERITY_HIGH := "HIGH"
const SEVERITY_MED := "MED"
const SEVERITY_LOW := "LOW"

const GPU_MOTION_MAX_CLONES := 20000
const GPU_RANDOM_MIN_CLONES := 256
const GPU_MOTION_MIN_WARN_CLONES := 500
const CPU_CLONER_HIGH_CLONES := 2000
const CLONER_MAX_TRIS := 250000
const SCENE_MAX_CLONER_TRIS := 400000
const SCENE_MAX_STATIC_TRIS := 20000
const MESH_MAX_TRIS := 5000
const UNDEFORMED_SPHERE_MAX_SEGMENTS := 80
const DEFORMED_SPHERE_INFO_SEGMENTS := 120
const MICRO_PARTICLE_RADIUS := 0.05
const MICRO_PARTICLE_MAX_SEGMENTS := 6
const MICRO_PARTICLE_MIN_CLONES := 200
const LIT_MICRO_PARTICLE_RADIUS := 0.04
const LIT_MICRO_PARTICLE_MIN_CLONES := 1000
const BLEND_OVERDRAW_MIN_CLONES := 2000
const FRAG_NOISE_MAX_OCTAVES := 6
const FRAG_NOISE_DOUBLE_SIDED_MAX_OCTAVES := 4
const MAX_VERTEX_NOISE_SLOTS := 4
const PLANE_VERTEX_NOISE_MIN_SEGMENTS := 24
const DEFAULT_NOISE_OCTAVES := 5.0
const MAX_MOBILE_LIGHTS := 3
const LARGE_LIGHT_RANGE := 1000.0
const MAX_BLOOM_RESOLUTION := 256
const MAX_TEXTURE_DIM := 1024
const SCENE_MAX_ASTC_BYTES := 3 * 1024 * 1024
const MAX_LSYSTEM_PULSE_CAPACITY := 64
const MAX_LSYSTEM_SUBDIVISIONS := 6
const MAX_LSYSTEM_RADIAL := 10

const ANIMATED_CURL_PARAMS: PackedStringArray = [
	"params/follow",
	"params/align",
	"params/phase",
	"params/birthSpread",
	"params/fadeIn",
	"params/fadeOut",
	"params/timeScale",
	"params/loopPeriod",
]
const NODE_TRANSFORM_PROPS: PackedStringArray = [
	"position",
	"rotation",
	"scale",
	"visible",
	"translation",
]


static func audit_scene(scene: SKScene) -> Dictionary:
	var findings: Array[Dictionary] = []
	var by_node := {}
	var summary := {
		"static_tris": 0,
		"cloner_tris": 0,
		"gpu_instances": 0,
		"cpu_instances": 0,
		"max_frag_octaves": 0,
		"light_count": 0,
		"texture_count": 0,
		"est_astc_bytes": 0,
	}
	if scene == null:
		return {"findings": findings, "summary": summary, "by_node": by_node}
	var scene_context := _collect_scene_context(scene)
	summary.light_count = scene_context.lights.size()
	var seen_textures := {}
	var seen_materials := {}
	var reported_intrinsic := {}
	var material_cache := {}
	var no_lights_or_ibl: bool = scene_context.lights.is_empty() and (not scene_context.has_ibl)
	for mesh in scene_context.meshes:
		var mesh_tris := _estimate_mesh_tris(mesh)
		var is_instanced_source := _is_instanced_source_mesh(mesh, scene_context)
		if not is_instanced_source:
			summary.static_tris += mesh_tris
		var mesh_findings := _audit_mesh_with_context(mesh, scene_context, mesh_tris, material_cache, reported_intrinsic)
		_append_findings(findings, by_node, mesh_findings)
		for material in _collect_mesh_materials(mesh):
			seen_materials[material] = true
			var analysis: Dictionary = _get_material_analysis(material, material_cache)
			if int(analysis.frag_octaves) > int(summary.max_frag_octaves):
				summary.max_frag_octaves = int(analysis.frag_octaves)
			_accumulate_textures(analysis.textures, seen_textures, summary)
	for material in scene.materials:
		if material == null or seen_materials.has(material):
			continue
		seen_materials[material] = true
		var analysis: Dictionary = _get_material_analysis(material, material_cache)
		if int(analysis.frag_octaves) > int(summary.max_frag_octaves):
			summary.max_frag_octaves = int(analysis.frag_octaves)
		_accumulate_textures(analysis.textures, seen_textures, summary)
		var mat_findings := _audit_material_on_node(scene, material, false, no_lights_or_ibl, analysis, reported_intrinsic)
		_append_findings(findings, by_node, mat_findings)
	for cloner in scene_context.cloners:
		var stats := _compute_cloner_stats(cloner, scene_context)
		summary.cloner_tris += stats.total_tris
		if stats.gpu_eligible:
			summary.gpu_instances += stats.count
		elif not stats.is_static:
			summary.cpu_instances += stats.count
		_append_findings(findings, by_node, _audit_cloner_with_stats(cloner, stats))
	for light in scene_context.lights:
		_append_findings(findings, by_node, audit_light(light))
	for lsystem in scene_context.lsystems:
		_append_findings(findings, by_node, audit_lsystem(lsystem))
	_append_findings(findings, by_node, audit_scene_level(scene, summary))
	findings.sort_custom(_compare_findings)
	return {"findings": findings, "summary": summary, "by_node": by_node}


static func audit_scene_level(scene: SKScene, summary := {}) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	if scene == null:
		return findings
	if scene.render != null:
		findings.append_array(_audit_render_settings(scene, scene.render))
	if summary.is_empty():
		return findings
	if int(summary.get("light_count", 0)) > MAX_MOBILE_LIGHTS:
		findings.append(_finding(SEVERITY_MED, scene, "too_many_lights", "Scene has %d dynamic lights (recommended <= %d on mobile)" % [int(summary.light_count), MAX_MOBILE_LIGHTS], "Bake static fill lights into IBL or reduce light count"))
	if int(summary.get("est_astc_bytes", 0)) > SCENE_MAX_ASTC_BYTES:
		var mb := float(summary.est_astc_bytes) / (1024.0 * 1024.0)
		findings.append(_finding(SEVERITY_MED, scene, "texture_budget", "Scene textures estimate ~%.1f MB ASTC 4x4 across %d images" % [mb, int(summary.texture_count)], "Downscale masks/diffuse textures to 512x512 where detail allows"))
	if int(summary.get("static_tris", 0)) > SCENE_MAX_STATIC_TRIS:
		findings.append(_finding(SEVERITY_MED, scene, "scene_static_tris", "Scene has %d static triangles (recommended <= %d)" % [int(summary.static_tris), SCENE_MAX_STATIC_TRIS], "Decimate dense imported meshes or reduce procedural segments"))
	if int(summary.get("cloner_tris", 0)) > SCENE_MAX_CLONER_TRIS:
		findings.append(_finding(SEVERITY_HIGH, scene, "scene_cloner_tris", "Scene cloners emit %d total triangles (recommended <= %d)" % [int(summary.cloner_tris), SCENE_MAX_CLONER_TRIS], "Reduce cloner instance counts or simplify particle meshes"))
	return findings


static func audit_light(light: SKLight) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	if light == null:
		return findings
	if light.lightType == "point" or light.lightType == "spot":
		if light.range >= LARGE_LIGHT_RANGE:
			findings.append(_finding(SEVERITY_MED, light, "infinite_light_range", "Light '%s' (%s) has range %.1f which disables Filament froxel culling" % [light.name, light.lightType, light.range], "Set a finite falloff range covering only the illuminated area"))
	if light.castShadows:
		findings.append(_finding(SEVERITY_LOW, light, "shadow_casting_light", "Light '%s' casts shadows (adds shadow pass and shadowReceiver shader variants)" % light.name, "Disable castShadows unless real-time shadows are visibly required"))
	return findings


static func audit_lsystem(lsystem: SKLSystem) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	if lsystem == null:
		return findings
	if bool(lsystem.pulse.get("enabled", false)):
		var capacity := int(lsystem.pulse.get("capacity", 128))
		if capacity > MAX_LSYSTEM_PULSE_CAPACITY:
			findings.append(_finding(SEVERITY_MED, lsystem, "lsystem_pulse_capacity", "L-System '%s' pulse capacity is %d (loops texelFetch per trunk pixel)" % [lsystem.name, capacity], "Lower pulse.capacity to <= %d if fewer pulses are simultaneously active" % MAX_LSYSTEM_PULSE_CAPACITY))
	var subdivisions := int(lsystem.curve.get("subdivisions", 4))
	if subdivisions > MAX_LSYSTEM_SUBDIVISIONS:
		findings.append(_finding(SEVERITY_MED, lsystem, "lsystem_subdivisions", "L-System '%s' curve subdivisions=%d increases per-frame CPU mesh rebuild cost" % [lsystem.name, subdivisions], "Keep curve.subdivisions <= %d for smooth mobile growth" % MAX_LSYSTEM_SUBDIVISIONS))
	var radial := int(lsystem.render.get("radial", 6))
	if radial > MAX_LSYSTEM_RADIAL:
		findings.append(_finding(SEVERITY_MED, lsystem, "lsystem_radial", "L-System '%s' tube radial=%d multiplies dynamic trunk vertices" % [lsystem.name, radial], "Keep render.radial <= %d on mobile" % MAX_LSYSTEM_RADIAL))
	return findings


static func format_node_warnings(findings: Array) -> PackedStringArray:
	var out := PackedStringArray()
	for entry in findings:
		if entry is Dictionary:
			out.append(format_warning(entry as Dictionary))
	return out


static func format_warning(entry: Dictionary) -> String:
	var severity := String(entry.get("severity", SEVERITY_MED))
	var message := String(entry.get("message", ""))
	var hint := String(entry.get("hint", ""))
	if hint != "":
		return "[mobile/%s] %s. %s." % [severity, message, hint]
	return "[mobile/%s] %s." % [severity, message]


static func format_summary(summary: Dictionary) -> String:
	var astc_mb := float(summary.get("est_astc_bytes", 0)) / (1024.0 * 1024.0)
	var static_k := float(summary.get("static_tris", 0)) / 1000.0
	var cloner_k := float(summary.get("cloner_tris", 0)) / 1000.0
	var gpu_k := float(summary.get("gpu_instances", 0)) / 1000.0
	var cpu_k := float(summary.get("cpu_instances", 0)) / 1000.0
	return "Static: %.1fk tris | Cloners: %.1fk tris (GPU %.1fk / CPU %.1fk) | Max frag noise: %d oct | Lights: %d | ASTC: ~%.1f MB" % [
		static_k,
		cloner_k,
		gpu_k,
		cpu_k,
		int(summary.get("max_frag_octaves", 0)),
		int(summary.get("light_count", 0)),
		astc_mb,
	]


static func _append_findings(all_findings: Array[Dictionary], by_node: Dictionary, items: Array[Dictionary]) -> void:
	for entry in items:
		all_findings.append(entry)
		var owner = entry.get("node")
		if owner != null:
			if not by_node.has(owner):
				by_node[owner] = []
			by_node[owner].append(entry)


static func _audit_render_settings(scene: SKScene, render: SKRenderSettings) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	var bloom_on := bool(render.get("bloom/enabled"))
	var bloom_res := int(render.get("bloom/resolution"))
	var bloom_quality := String(render.get("bloom/quality"))
	if bloom_on and (bloom_res > MAX_BLOOM_RESOLUTION or bloom_quality == "HIGH" or bloom_quality == "ULTRA"):
		findings.append(_finding(SEVERITY_MED, scene, "heavy_bloom", "Bloom resolution=%d quality=%s is heavy on mobile TBDR GPUs" % [bloom_res, bloom_quality], "Use resolution <= %d and quality LOW or MEDIUM where visuals allow" % MAX_BLOOM_RESOLUTION))
	if bool(render.get("ssao/enabled")):
		findings.append(_finding(SEVERITY_HIGH, scene, "mobile_ssao", "SSAO is enabled in SKRenderSettings (expensive full-screen pass on mobile)", "Disable SSAO for mobile scenes"))
	if bool(render.get("depthOfField/enabled")):
		findings.append(_finding(SEVERITY_HIGH, scene, "mobile_dof", "Depth of Field is enabled in SKRenderSettings (expensive on mobile GPUs)", "Disable depthOfField for mobile scenes"))
	if bool(render.get("screenSpaceReflections/enabled")):
		findings.append(_finding(SEVERITY_HIGH, scene, "mobile_ssr", "Screen-space reflections are enabled (heavy pass + extra shader variants)", "Disable screenSpaceReflections and use IBL reflections"))
	if bool(render.get("taa/enabled")):
		findings.append(_finding(SEVERITY_MED, scene, "mobile_taa", "TAA is enabled (adds motionVectors shader variants and history pass)", "Prefer FXAA on mobile"))
	if bool(render.get("msaa/enabled")):
		findings.append(_finding(SEVERITY_MED, scene, "mobile_msaa", "MSAA is enabled (increases mobile tile memory and bandwidth)", "Prefer FXAA or disable MSAA on mobile"))
	return findings


static func _audit_mesh_with_context(mesh: SKMesh, context: Dictionary, mesh_tris: int, material_cache: Dictionary, reported_intrinsic: Dictionary) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	if mesh == null:
		return findings
	var has_deformer := _has_child_deformer(mesh)
	var is_plane := mesh.datablock is SKPlane
	if mesh.datablock is SKSphere:
		var sphere := mesh.datablock as SKSphere
		if (not has_deformer) and sphere.segments >= UNDEFORMED_SPHERE_MAX_SEGMENTS:
			findings.append(_finding(SEVERITY_MED, mesh, "dense_sphere", "Undeformed sphere '%s' has segments=%d (%d tris)" % [mesh.name, sphere.segments, mesh_tris], "Lower segments to 24-48 unless a bend deformer requires extra density"))
		elif has_deformer and sphere.segments >= DEFORMED_SPHERE_INFO_SEGMENTS:
			findings.append(_finding(SEVERITY_LOW, mesh, "deformed_dense_sphere", "Deformed sphere '%s' has segments=%d (%d verts recomputed on CPU when deformer animates)" % [mesh.name, sphere.segments, _estimate_sphere_verts(sphere.segments)], "Keep deformer static when idle or verify bend angle requires this density"))
	elif mesh.datablock is SKImportedMesh:
		if mesh_tris > MESH_MAX_TRIS:
			findings.append(_finding(SEVERITY_MED, mesh, "dense_imported_mesh", "Imported mesh '%s' has %d triangles (recommended <= %d)" % [mesh.name, mesh_tris, MESH_MAX_TRIS], "Decimate geometry before export if silhouette allows"))
	var materials := _collect_mesh_materials(mesh)
	var no_lights_or_ibl: bool = context.has_scene and context.lights.is_empty() and (not context.has_ibl)
	for material in materials:
		var analysis: Dictionary = _get_material_analysis(material, material_cache)
		findings.append_array(_audit_material_on_node(mesh, material, is_plane, no_lights_or_ibl, analysis, reported_intrinsic))
	if context.has_scene:
		var is_unused_hidden: bool = (not mesh.visible) and (not _is_instanced_source_mesh(mesh, context)) and (not context.animated_nodes.has(mesh))
		if is_unused_hidden and mesh_tris > 0:
			findings.append(_finding(SEVERITY_LOW, mesh, "unused_hidden_mesh", "Hidden mesh '%s' (%d tris) is unused by cloners, L-systems, or animations" % [mesh.name, mesh_tris], "Clear its datablock or delete it before export to avoid bundling dead geometry"))
	return findings


static func _is_instanced_source_mesh(mesh: SKMesh, context: Dictionary) -> bool:
	if context.cloner_source_meshes.has(mesh):
		return true
	if mesh.datablock != null and mesh.datablock.uid != "" and context.lsystem_module_datablocks.has(mesh.datablock.uid):
		return true
	return false


static func _get_material_analysis(material: SKMaterial, cache: Dictionary) -> Dictionary:
	if cache.has(material):
		return cache[material]
	var analysis := _analyze_material_graph(material)
	cache[material] = analysis
	return analysis


static func _analyze_material_graph(material: SKMaterial) -> Dictionary:
	var reachable := _reachable_nodes(material)
	var frag_octaves := 0
	var requested_vtx_slots := 0
	var vtx_used := 0
	var noise_names: PackedStringArray = []
	var has_vertex_noise := false
	var oversized_textures: Array[Dictionary] = []
	var textures: Array[Texture2D] = []
	for node in reachable:
		if node.type == "scenekit_noise":
			var vals := node.param_values()
			var octaves := int(clampf(floorf(float(vals.get("octaves", DEFAULT_NOISE_OCTAVES)) + 0.5), 1.0, 16.0))
			var vtx_oct := int(clampf(floorf(float(vals.get("vertexOctaves", 0.0)) + 0.5), 0.0, float(octaves)))
			var effective_vtx_oct := 0
			if vtx_oct > 0:
				has_vertex_noise = true
				var is_turb := String(vals.get("noiseType", "perlin")) == "turbulence"
				requested_vtx_slots += vtx_oct if is_turb else 1
				if is_turb and vtx_used + vtx_oct <= MAX_VERTEX_NOISE_SLOTS:
					vtx_used += vtx_oct
					effective_vtx_oct = vtx_oct
				elif vtx_used < MAX_VERTEX_NOISE_SLOTS:
					vtx_used += 1
					effective_vtx_oct = vtx_oct
			var remaining := maxi(0, octaves - effective_vtx_oct)
			frag_octaves += remaining
			if remaining > 0:
				noise_names.append("%s(%d)" % [node.id, remaining])
		elif node.type == "scenekit_image":
			var tex = node.param_values().get("texture")
			if tex is Texture2D:
				var tex2d := tex as Texture2D
				textures.append(tex2d)
				var w := tex2d.get_width()
				var h := tex2d.get_height()
				if w > MAX_TEXTURE_DIM or h > MAX_TEXTURE_DIM:
					oversized_textures.append({"id": node.id, "width": w, "height": h})
	return {
		"frag_octaves": frag_octaves,
		"requested_vtx_slots": requested_vtx_slots,
		"noise_names": noise_names,
		"has_vertex_noise": has_vertex_noise,
		"oversized_textures": oversized_textures,
		"textures": textures,
	}


static func _audit_material_on_node(owner: Node, material: SKMaterial, is_plane: bool, no_lights_or_ibl: bool, analysis: Dictionary, reported_intrinsic: Dictionary) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	var label := material.resource_name if material.resource_name != "" else (material.material_id if material.material_id != "" else String(owner.name))
	var frag_octaves: int = analysis.frag_octaves
	var requested_vtx_slots: int = analysis.requested_vtx_slots
	var noise_names: PackedStringArray = analysis.noise_names
	var has_vertex_noise: bool = analysis.has_vertex_noise
	var limit := FRAG_NOISE_DOUBLE_SIDED_MAX_OCTAVES if (material.doubleSided or is_plane) else FRAG_NOISE_MAX_OCTAVES
	if frag_octaves >= limit:
		findings.append(_finding(SEVERITY_HIGH, owner, "fragment_noise_octaves", "Material '%s' on '%s' runs %d fragment 4D FBM octaves (%s)" % [label, owner.name, frag_octaves, ", ".join(noise_names)], "Set inputs/vertexOctaves on noise nodes to offload smooth FBM to vertices (up to 4 nodes in skVtx)"))
	if has_vertex_noise and is_plane and owner is SKMesh:
		var plane := (owner as SKMesh).datablock as SKPlane
		if plane.segments.x < PLANE_VERTEX_NOISE_MIN_SEGMENTS or plane.segments.y < PLANE_VERTEX_NOISE_MIN_SEGMENTS:
			findings.append(_finding(SEVERITY_MED, owner, "coarse_plane_vertex_noise", "Plane '%s' uses vertexOctaves with coarse segments=%s" % [owner.name, str(plane.segments)], "Increase plane segments to >= 32x32 (e.g. 48x48) for smooth vertex noise interpolation"))
	if material.materialType == "lit" and no_lights_or_ibl and material.link_baseColor == "" and not material.useRim and material.baseColor.r == 0.0 and material.baseColor.g == 0.0 and material.baseColor.b == 0.0:
		findings.append(_finding(SEVERITY_MED, owner, "lit_without_lights", "Material '%s' on '%s' is 'lit' in a scene with no lights or IBL" % [label, owner.name], "Switch materialType to 'unlit' to shrink shader size and speed up GPU"))
	var include_intrinsic := not reported_intrinsic.has(material)
	if include_intrinsic:
		reported_intrinsic[material] = true
		for entry in analysis.oversized_textures:
			var w: int = entry.width
			var h: int = entry.height
			var kb := int(roundf(float(w * h) * 1.333 / 1024.0))
			findings.append(_finding(SEVERITY_MED, owner, "oversized_texture", "Material '%s' node '%s' uses %dx%d texture (~%d KB ASTC)" % [label, entry.id, w, h, kb], "Resize to <= 1024x1024 (512x512 for masks/soft textures)"))
		if requested_vtx_slots > MAX_VERTEX_NOISE_SLOTS:
			findings.append(_finding(SEVERITY_MED, owner, "vertex_noise_slots", "Material '%s' requests %d vertex noise slots (max %d in skVtx)" % [label, requested_vtx_slots, MAX_VERTEX_NOISE_SLOTS], "Keep total vertex noise nodes (or turbulence hoisted octaves) <= 4"))
		if material.materialType == "lit" and material.transmission > 0.0 and material.transmission < 0.1:
			findings.append(_finding(SEVERITY_MED, owner, "tiny_transmission", "Material '%s' has transmission=%.3f which forces full-screen refraction pass" % [label, material.transmission], "Set transmission=0.0 if refraction is not visually needed"))
		_check_linear_slot_textures(owner, material, label, findings)
	return findings


static func _check_linear_slot_textures(owner: Node, material: SKMaterial, label: String, findings: Array[Dictionary]) -> void:
	for slot_id in [material.link_bump, material.link_opacity]:
		if slot_id == "":
			continue
		var node := material.node_by_id(slot_id)
		if node != null and node.type == "scenekit_image":
			var color_space := String(node.param_values().get("colorSpace", "srgb"))
			if color_space != "linear":
				findings.append(_finding(SEVERITY_LOW, owner, "srgb_mask_texture", "Material '%s' mask/bump node '%s' uses colorSpace='%s'" % [label, node.id, color_space], "Set colorSpace='linear' so masks share linear sampler arrays and skip sRGB decode"))


static func _audit_cloner_with_stats(cloner: SKCloner, stats: Dictionary) -> Array[Dictionary]:
	var findings: Array[Dictionary] = []
	if cloner == null:
		return findings
	var count: int = stats.count
	if count >= GPU_MOTION_MIN_WARN_CLONES and (not stats.gpu_eligible) and (not stats.is_static):
		var upload_kb := int(roundf(float(count * 64) / 1024.0))
		var severity := SEVERITY_HIGH if count >= CPU_CLONER_HIGH_CLONES else SEVERITY_MED
		findings.append(_finding(severity, cloner, "cpu_cloner_fallback", "Cloner '%s' (%d instances, ~%d KB/frame upload) runs on CPU: %s" % [cloner.name, count, upload_kb, stats.cpu_reason], "Keep effectors to [Attract?] + [Curl/Random] without fields and count <= %d to enable GPU motion" % GPU_MOTION_MAX_CLONES))
	if stats.total_tris > CLONER_MAX_TRIS:
		var tri_hint := "Lower particle sphere segments to 4-6 or reduce instance count" if (stats.has_overtessellated_micro_sphere or stats.avg_source_tris > 32) else "Reduce instance count or simplify source mesh"
		findings.append(_finding(SEVERITY_HIGH, cloner, "cloner_triangle_budget", "Cloner '%s' draws ~%d triangles (%d instances x avg %d tris)" % [cloner.name, stats.total_tris, count, stats.avg_source_tris], tri_hint))
	if count >= MICRO_PARTICLE_MIN_CLONES and stats.has_overtessellated_micro_sphere:
		findings.append(_finding(SEVERITY_HIGH, cloner, "micro_particle_segments", "Cloner '%s' instances tiny spheres (radius <= %.2f) with segments=%d" % [cloner.name, MICRO_PARTICLE_RADIUS, stats.max_micro_segments], "Reduce micro-particle sphere segments to 4-6 (GPU motion runs per-vertex)"))
	if count >= LIT_MICRO_PARTICLE_MIN_CLONES and stats.has_lit_micro_sphere:
		findings.append(_finding(SEVERITY_MED, cloner, "lit_micro_particles", "Cloner '%s' uses 'lit' shading on %d tiny particles (radius <= %.2f)" % [cloner.name, count, LIT_MICRO_PARTICLE_RADIUS], "Switch micro-particle materials to 'unlit' to cut shader size 4x and skip per-vertex normal inverse"))
	if count >= BLEND_OVERDRAW_MIN_CLONES and stats.has_blend_material:
		findings.append(_finding(SEVERITY_MED, cloner, "transparent_particle_overdraw", "Cloner '%s' draws %d alpha-blended particles (high mobile TBDR overdraw)" % [cloner.name, count], "Keep particle radii small or use opaque/additive blending where visually equivalent"))
	return findings


static func _compute_cloner_stats(cloner: SKCloner, context: Dictionary) -> Dictionary:
	var count := _cloner_instance_count(cloner)
	var motion := _check_gpu_motion(cloner, count, context)
	var resolved := _resolve_cloner_sources(cloner)
	var sources: Array[SKMesh] = resolved.meshes
	var slot_count: int = maxi(1, int(resolved.slot_count))
	var sum_tris := 0
	var has_overtessellated_micro_sphere := false
	var max_micro_segments := 0
	var has_lit_micro_sphere := false
	var has_blend_material := false
	for mesh in sources:
		sum_tris += _estimate_mesh_tris(mesh)
		var is_lit_micro := false
		if mesh.datablock is SKSphere:
			var sphere := mesh.datablock as SKSphere
			if sphere.radius <= MICRO_PARTICLE_RADIUS and sphere.segments > MICRO_PARTICLE_MAX_SEGMENTS:
				has_overtessellated_micro_sphere = true
				max_micro_segments = maxi(max_micro_segments, sphere.segments)
			if sphere.radius <= LIT_MICRO_PARTICLE_RADIUS:
				is_lit_micro = true
		for material in _collect_mesh_materials(mesh):
			if is_lit_micro and material.materialType == "lit":
				has_lit_micro_sphere = true
			if material.alphaMode == "blend":
				has_blend_material = true
	var avg_source_tris := int(roundf(float(sum_tris) / float(slot_count)))
	return {
		"count": count,
		"avg_source_tris": avg_source_tris,
		"total_tris": count * avg_source_tris,
		"gpu_eligible": motion.eligible,
		"is_static": motion.is_static or (not motion.eligible and not _cloner_is_dynamic(cloner, context)),
		"cpu_reason": motion.reason,
		"has_overtessellated_micro_sphere": has_overtessellated_micro_sphere,
		"max_micro_segments": max_micro_segments,
		"has_lit_micro_sphere": has_lit_micro_sphere,
		"has_blend_material": has_blend_material,
	}


static func _check_gpu_motion(cloner: SKCloner, count: int, context: Dictionary) -> Dictionary:
	if count == 0:
		return {"eligible": false, "is_static": true, "reason": ""}
	var effectors: Array[SKEffector] = []
	for ref in cloner.effectors:
		if ref == null or not ref.enabled or String(ref.node) == "":
			continue
		var target := cloner.get_node_or_null(ref.node)
		if target is SKEffector:
			effectors.append(target as SKEffector)
	if effectors.is_empty():
		return {"eligible": false, "is_static": true, "reason": ""}
	if cloner.mode != "grid":
		return {"eligible": false, "is_static": false, "reason": "distribution mode '%s' is CPU-only (only 'grid' supports GPU motion)" % cloner.mode}
	if count > GPU_MOTION_MAX_CLONES:
		return {"eligible": false, "is_static": false, "reason": "%d instances exceeds GPU motion limit (%d)" % [count, GPU_MOTION_MAX_CLONES]}
	var cloner_props: PackedStringArray = context.animated_props.get(cloner, PackedStringArray())
	for prop in cloner_props:
		if not prop.begins_with("cloner/distribution/size"):
			return {"eligible": false, "is_static": false, "reason": "cloner animates '%s' (only cloner/distribution/size fits GPU motion)" % prop}
	for eff in effectors:
		for field_ref in eff.fields:
			if field_ref != null and field_ref.enabled and String(field_ref.node) != "":
				return {"eligible": false, "is_static": false, "reason": "effector '%s' has an enabled field" % eff.name}
		if not (eff.type == "attract" or eff.type == "curl" or eff.type == "random"):
			return {"eligible": false, "is_static": false, "reason": "effector '%s' has unsupported type '%s'" % [eff.name, eff.type]}
	var idx := 0
	var has_attract := false
	if effectors[0].type == "attract":
		var spread := float(effectors[0].get("params/spread"))
		if not is_zero_approx(spread):
			return {"eligible": false, "is_static": false, "reason": "attract effector '%s' has spread=%.2f (must be 0)" % [effectors[0].name, spread]}
		var bad_attract := _first_disallowed_prop(context, effectors[0], func(p: String) -> bool: return p == "params/strength" or p.begins_with("params/point"))
		if bad_attract != "":
			return {"eligible": false, "is_static": false, "reason": "attract effector '%s' animates unsupported property '%s'" % [effectors[0].name, bad_attract]}
		has_attract = true
		idx = 1
	var rest_count := effectors.size() - idx
	if rest_count == 1:
		var only := effectors[idx]
		if only.type == "curl":
			var bad_curl := _first_disallowed_prop(context, only, _is_curl_animatable)
			if bad_curl != "":
				return {"eligible": false, "is_static": false, "reason": "curl effector '%s' animates unsupported property '%s'" % [only.name, bad_curl]}
			return {"eligible": true, "is_static": false, "reason": ""}
		if only.type == "random":
			var bad_rand := _first_disallowed_prop(context, only, func(p: String) -> bool: return p.begins_with("params/"))
			if bad_rand != "":
				return {"eligible": false, "is_static": false, "reason": "random effector '%s' animates unsupported property '%s'" % [only.name, bad_rand]}
			if count < GPU_RANDOM_MIN_CLONES:
				return {"eligible": false, "is_static": false, "reason": "random-only cloner under %d instances runs on CPU" % GPU_RANDOM_MIN_CLONES}
			return {"eligible": true, "is_static": false, "reason": ""}
	elif rest_count == 2:
		var first := effectors[idx]
		var second := effectors[idx + 1]
		if first.type == "curl" and second.type == "random":
			var bad_curl := _first_disallowed_prop(context, first, _is_curl_animatable)
			if bad_curl != "":
				return {"eligible": false, "is_static": false, "reason": "curl effector '%s' animates unsupported property '%s'" % [first.name, bad_curl]}
			var bad_rand := _first_disallowed_prop(context, second, func(p: String) -> bool: return p.begins_with("params/"))
			if bad_rand != "":
				return {"eligible": false, "is_static": false, "reason": "random effector '%s' animates unsupported property '%s'" % [second.name, bad_rand]}
			return {"eligible": true, "is_static": false, "reason": ""}
		if first.type == "random" and second.type == "random":
			if has_attract:
				return {"eligible": false, "is_static": false, "reason": "attract cannot be combined with two random effectors on GPU"}
			if not cloner_props.is_empty():
				return {"eligible": false, "is_static": false, "reason": "animated cloner cannot combine with scale-only pre-random on GPU"}
			var pos_val = first.get("params/position")
			var rot_val = first.get("params/rotation")
			var pos: Vector3 = pos_val if pos_val is Vector3 else Vector3.ZERO
			var rot: Vector3 = rot_val if rot_val is Vector3 else Vector3.ZERO
			if pos != Vector3.ZERO or rot != Vector3.ZERO:
				return {"eligible": false, "is_static": false, "reason": "first random effector '%s' has non-zero position/rotation (only scale-only pre-random fits GPU motion)" % first.name}
			var bad_pre := _first_disallowed_prop(context, first, func(_p: String) -> bool: return false)
			if bad_pre != "":
				return {"eligible": false, "is_static": false, "reason": "pre-random effector '%s' animates '%s' (must be static for GPU motion)" % [first.name, bad_pre]}
			var bad_rand := _first_disallowed_prop(context, second, func(p: String) -> bool: return p.begins_with("params/"))
			if bad_rand != "":
				return {"eligible": false, "is_static": false, "reason": "random effector '%s' animates unsupported property '%s'" % [second.name, bad_rand]}
			if count < GPU_RANDOM_MIN_CLONES:
				return {"eligible": false, "is_static": false, "reason": "random-only cloner under %d instances runs on CPU" % GPU_RANDOM_MIN_CLONES}
			return {"eligible": true, "is_static": false, "reason": ""}
	var types := PackedStringArray()
	for eff in effectors:
		types.append(eff.type)
	return {"eligible": false, "is_static": false, "reason": "effector chain [%s] does not match GPU motion patterns" % ", ".join(types)}


static func _is_node_animated(node: Node, context: Dictionary) -> bool:
	var current := node
	while current != null:
		if context.animated_nodes.has(current):
			return true
		current = current.get_parent()
	return false


static func _cloner_is_dynamic(cloner: SKCloner, context: Dictionary) -> bool:
	if _is_node_animated(cloner, context):
		return true
	for ref in cloner.effectors:
		if ref == null or not ref.enabled or String(ref.node) == "":
			continue
		var eff := cloner.get_node_or_null(ref.node) as SKEffector
		if eff == null:
			continue
		if eff.type == "curl" or _is_node_animated(eff, context):
			return true
		for field_ref in eff.fields:
			if field_ref == null or not field_ref.enabled or String(field_ref.node) == "":
				continue
			var field := eff.get_node_or_null(field_ref.node) as SKField
			if field == null:
				continue
			if _is_node_animated(field, context):
				return true
			if field.shape_type == "random" and String(field.get("shape/drive")) == "auto":
				return true
	return false


static func _first_disallowed_prop(context: Dictionary, node: Node, allow: Callable) -> String:
	var props: PackedStringArray = context.animated_props.get(node, PackedStringArray())
	for prop in props:
		if not allow.call(prop):
			return prop
	return ""


static func _is_curl_animatable(prop: String) -> bool:
	for allowed in ANIMATED_CURL_PARAMS:
		if prop == allowed or prop.begins_with(allowed + "/"):
			return true
	return false


static func _cloner_instance_count(cloner: SKCloner) -> int:
	match cloner.mode:
		"radial":
			return maxi(0, int(cloner.get("cloner/distribution/radial_count")))
		"modules":
			return maxi(0, int(cloner.get("cloner/distribution/modules_count")))
		_:
			var grid = cloner.get("cloner/distribution/count")
			if grid is Vector3i:
				var v := grid as Vector3i
				return maxi(0, v.x) * maxi(0, v.y) * maxi(0, v.z)
			return 1


static func _resolve_cloner_sources(cloner: SKCloner) -> Dictionary:
	var out: Array[SKMesh] = []
	var roots: Array[Node] = []
	if cloner.sources.is_empty():
		for child in cloner.get_children():
			if child is SKMesh or (child is Node3D and not (child is SKBlock) and not (child is Camera3D)):
				roots.append(child)
	else:
		for path in cloner.sources:
			if String(path) == "":
				continue
			var node := cloner.get_node_or_null(path)
			if node != null:
				roots.append(node)
	for node in roots:
		var stack: Array[Node] = [node]
		while not stack.is_empty():
			var current := stack.pop_back()
			if current is SKMesh:
				out.append(current as SKMesh)
			else:
				for child in current.get_children():
					stack.append(child)
	return {"slot_count": roots.size(), "meshes": out}


static func _collect_scene_context(scene: SKScene) -> Dictionary:
	var ctx := {
		"has_scene": scene != null,
		"has_ibl": scene != null and scene.environment != null and scene.environment.ibl_uid != "",
		"meshes": [] as Array[SKMesh],
		"cloners": [] as Array[SKCloner],
		"lights": [] as Array[SKLight],
		"lsystems": [] as Array[SKLSystem],
		"cloner_source_meshes": {},
		"lsystem_module_datablocks": {},
		"animated_nodes": {},
		"animated_props": {},
	}
	if scene == null:
		return ctx
	var stack: Array[Node] = [scene]
	var players: Array[AnimationPlayer] = []
	while not stack.is_empty():
		var node := stack.pop_back()
		for child in node.get_children():
			stack.append(child)
		if node is SKMesh:
			ctx.meshes.append(node as SKMesh)
		elif node is SKCloner:
			var cloner := node as SKCloner
			ctx.cloners.append(cloner)
			var resolved := _resolve_cloner_sources(cloner)
			for src in resolved.meshes:
				ctx.cloner_source_meshes[src] = true
		elif node is SKLight:
			ctx.lights.append(node as SKLight)
		elif node is SKLSystem:
			var lsystem := node as SKLSystem
			ctx.lsystems.append(lsystem)
			for module_entry in lsystem.modules.values():
				if module_entry is Dictionary:
					var db_uid := String((module_entry as Dictionary).get("datablock", ""))
					if db_uid != "":
						ctx.lsystem_module_datablocks[db_uid] = true
		elif node is AnimationPlayer:
			players.append(node as AnimationPlayer)
	for player in players:
		var anim_root := player.get_node_or_null(player.root_node)
		if anim_root == null:
			anim_root = scene
		for anim_name in player.get_animation_list():
			if String(anim_name) == "RESET":
				continue
			var anim := player.get_animation(anim_name)
			if anim == null:
				continue
			for t in anim.get_track_count():
				if not anim.track_is_enabled(t):
					continue
				var track_path := anim.track_get_path(t)
				var target := anim_root.get_node_or_null(NodePath(track_path.get_concatenated_names()))
				if target == null:
					continue
				ctx.animated_nodes[target] = true
				if target is SKCloner or target is SKEffector:
					var prop := _resolve_animated_block_prop(target as SKBlock, track_path)
					if prop != "":
						_record_animated_prop(ctx.animated_props, target, prop)
	if scene.bindings_graph != null:
		for graph_node in scene.bindings_graph.nodes:
			if graph_node == null or String(graph_node.target) == "" or String(graph_node.target) == ".":
				continue
			var target := scene.get_node_or_null(graph_node.target)
			if target == null:
				continue
			ctx.animated_nodes[target] = true
			if (target is SKCloner or target is SKEffector) and graph_node.type == "property" and graph_node.target_resource == "":
				for port in graph_node.ports:
					var prop := String(port)
					if prop != "":
						_record_animated_prop(ctx.animated_props, target, prop)
				for port in graph_node.links.keys():
					if String(graph_node.links[port]) == "":
						continue
					var prop := String(port)
					if prop != "":
						_record_animated_prop(ctx.animated_props, target, prop)
	return ctx


static func _resolve_animated_block_prop(block: SKBlock, track_path: NodePath) -> String:
	if track_path.get_subname_count() == 0:
		return ""
	var head := String(track_path.get_subname(0))
	if _is_node_transform_prop(head):
		return ""
	var schema := block.param_schema()
	if schema != null and schema.index.has(head):
		return String(schema.index[head].path)
	return head


static func _is_node_transform_prop(prop: String) -> bool:
	for name in NODE_TRANSFORM_PROPS:
		if prop == name or prop.begins_with(name + ".") or prop.begins_with(name + "/"):
			return true
	return false


static func _record_animated_prop(animated_props: Dictionary, target: Node, prop: String) -> void:
	var list: PackedStringArray = animated_props.get(target, PackedStringArray())
	if not list.has(prop):
		list.append(prop)
		animated_props[target] = list


static func _collect_mesh_materials(mesh: SKMesh) -> Array[SKMaterial]:
	var out: Array[SKMaterial] = []
	var seen := {}
	if mesh.material != null and not seen.has(mesh.material):
		seen[mesh.material] = true
		out.append(mesh.material)
	for surface_mat in mesh.surface_materials:
		if surface_mat != null and not seen.has(surface_mat):
			seen[surface_mat] = true
			out.append(surface_mat)
	return out


static func _reachable_nodes(material: SKMaterial) -> Array[SKMatNode]:
	var by_id := {}
	for node in material.nodes:
		if node != null and node.id != "":
			by_id[node.id] = node
	var visited := {}
	var out: Array[SKMatNode] = []
	var queue: Array[String] = []
	for slot_id in [material.link_baseColor, material.link_emissive, material.link_opacity, material.link_bump]:
		if slot_id != "":
			queue.append(slot_id)
	while not queue.is_empty():
		var current_id := queue.pop_back()
		if visited.has(current_id) or not by_id.has(current_id):
			continue
		visited[current_id] = true
		var node: SKMatNode = by_id[current_id]
		out.append(node)
		for linked in node.links.values():
			var target_id := String(linked)
			if target_id != "" and not visited.has(target_id):
				queue.append(target_id)
	return out


static func _accumulate_textures(textures: Array, seen: Dictionary, summary: Dictionary) -> void:
	for tex in textures:
		if tex is Texture2D and not seen.has(tex):
			seen[tex] = true
			var tex2d := tex as Texture2D
			summary.texture_count += 1
			summary.est_astc_bytes += int(roundf(float(tex2d.get_width() * tex2d.get_height()) * 1.333))


static func _has_child_deformer(mesh: SKMesh) -> bool:
	for child in mesh.get_children():
		if child is SKDeformer:
			return true
	return false


static func _estimate_mesh_tris(mesh: SKMesh) -> int:
	if mesh.datablock is SKSphere:
		return _estimate_sphere_tris((mesh.datablock as SKSphere).segments)
	if mesh.datablock is SKPlane:
		var segs := (mesh.datablock as SKPlane).segments
		return maxi(1, segs.x) * maxi(1, segs.y) * 2
	if mesh.datablock is SKImportedMesh:
		return _count_imported_tris(mesh.datablock as SKImportedMesh)
	return 0


static func _estimate_sphere_tris(segments: int) -> int:
	var lon := maxi(3, segments)
	var lat := maxi(2, segments / 2)
	return lon * lat * 2


static func _estimate_sphere_verts(segments: int) -> int:
	var lon := maxi(3, segments)
	var lat := maxi(2, segments / 2)
	return (lon + 1) * (lat + 1)


static func _count_imported_tris(imported: SKImportedMesh) -> int:
	if imported == null or imported.mesh == null:
		return 0
	var tris := 0
	var array_mesh := imported.mesh as ArrayMesh
	for surface in imported.mesh.get_surface_count():
		if array_mesh != null:
			var index_len := array_mesh.surface_get_array_index_len(surface)
			tris += (index_len if index_len > 0 else array_mesh.surface_get_array_len(surface)) / 3
			continue
		var arrays := imported.mesh.surface_get_arrays(surface)
		if arrays.size() <= Mesh.ARRAY_INDEX:
			continue
		var indices = arrays[Mesh.ARRAY_INDEX]
		if indices is PackedInt32Array and indices.size() > 0:
			tris += indices.size() / 3
		else:
			var verts = arrays[Mesh.ARRAY_VERTEX]
			if verts is PackedVector3Array:
				tris += verts.size() / 3
	return tris


static func _finding(severity: String, node: Node, code: String, message: String, hint: String) -> Dictionary:
	return {
		"severity": severity,
		"node": node,
		"code": code,
		"message": message,
		"hint": hint,
	}


static func _severity_rank(severity: String) -> int:
	match severity:
		SEVERITY_HIGH:
			return 0
		SEVERITY_MED:
			return 1
		_:
			return 2


static func _compare_findings(a: Dictionary, b: Dictionary) -> bool:
	var ra := _severity_rank(String(a.get("severity", SEVERITY_LOW)))
	var rb := _severity_rank(String(b.get("severity", SEVERITY_LOW)))
	if ra != rb:
		return ra < rb
	return String(a.get("code", "")) < String(b.get("code", ""))
