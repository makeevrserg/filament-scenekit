@tool
class_name SKMatShader
extends RefCounted

const EMISSION_SCALE := 0.02
const LIB := """
float sk_luma(vec3 c) { return clamp(dot(c, vec3(0.2126, 0.7152, 0.0722)), 0.0, 1.0); }
vec2 sk_xf2(vec2 uv, vec3 scale, vec3 rot_deg, vec3 trans) {
	vec2 p = vec2(uv.x, 1.0 - uv.y);
	float a = radians(rot_deg.z);
	float c = cos(a);
	float s = sin(a);
	vec2 q = (mat2(vec2(c, -s), vec2(s, c)) * ((p - vec2(0.5)) - trans.xy)) / (max(abs(scale.xy), vec2(1e-6)) * (step(vec2(0.0), scale.xy) * 2.0 - vec2(1.0))) + vec2(0.5);
	return vec2(q.x, 1.0 - q.y);
}
float sk_gen(vec2 uv, int kind, float sides) {
	if (kind == 1) {
		return length(uv - vec2(0.5)) * 2.0;
	}
	if (kind == 2) {
		vec2 c = uv - vec2(0.5);
		float n = max(floor(sides + 0.5), 3.0);
		float sector = 6.2831855 / n;
		float a = atan(c.y, c.x);
		return length(c) * 2.0 * cos(a - sector * floor(a / sector + 0.5));
	}
	return uv.x;
}
float sk_hash(vec3 p) {
	p = fract(p * 0.3183099 + vec3(0.1, 0.2, 0.3));
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float sk_vnoise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(sk_hash(i), sk_hash(i + vec3(1.0, 0.0, 0.0)), f.x), mix(sk_hash(i + vec3(0.0, 1.0, 0.0)), sk_hash(i + vec3(1.0, 1.0, 0.0)), f.x), f.y),
		mix(mix(sk_hash(i + vec3(0.0, 0.0, 1.0)), sk_hash(i + vec3(1.0, 0.0, 1.0)), f.x), mix(sk_hash(i + vec3(0.0, 1.0, 1.0)), sk_hash(i + vec3(1.0, 1.0, 1.0)), f.x), f.y), f.z);
}
float sk_fbm(vec3 p, float octaves, float omega, float lacunarity) {
	float acc = 0.0;
	float amp = 1.0;
	float norm = 0.0;
	for (int i = 0; i < 4; i++) {
		if (float(i) >= octaves) {
			break;
		}
		acc += amp * sk_vnoise(p);
		norm += amp;
		amp *= omega;
		p *= lacunarity;
	}
	return acc / max(norm, 1e-5);
}
float sk_bump_luma(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
vec3 sk_bump(float h, vec3 P, vec3 N) {
	vec3 dpdx = dFdx(P);
	vec3 dpdy = dFdy(P);
	vec3 r1 = cross(dpdy, N);
	float det = dot(dpdx, r1);
	float dhx = dFdx(h);
	float dhy = dFdy(h);
	if (abs(det) <= 1e-10) {
		return N;
	}
	vec3 perturbed = N * abs(det) - ((r1 * dhx + cross(N, dpdx) * dhy) * sign(det));
	float plen = length(perturbed);
	return (plen > 1e-10) ? (perturbed / plen) : N;
}
"""

var _material: Dictionary
var _images: Array
var _uniforms := {}
var _declared := {}
var _body := PackedStringArray()
var _vars := {}
var _textures := {}
var _uses_noise := false


static func build(material: Dictionary, images: Array) -> Dictionary:
	var generator := SKMatShader.new()
	return generator._generate(material, images)


static func apply_property(shader_material: ShaderMaterial, uniforms: Dictionary, property: String, value: Variant) -> void:
	if not uniforms.has(property):
		return
	var info: Dictionary = uniforms[property]
	var converted: Variant = value
	if value is PackedFloat32Array:
		var array: PackedFloat32Array = value
		if info.type == "vec3" and array.size() >= 3:
			converted = Vector3(array[0], array[1], array[2])
		elif info.type == "vec4" and array.size() >= 3:
			converted = Vector4(array[0], array[1], array[2], array[3] if array.size() > 3 else 1.0)
		else:
			return
	elif info.type == "float":
		converted = float(value)
	elif info.type == "vec3" or info.type == "vec4":
		return
	shader_material.set_shader_parameter(info.name, converted)


func _generate(material: Dictionary, images: Array) -> Dictionary:
	_material = material
	_images = images
	var links: Dictionary = material.get("links", {})
	var lit: bool = material.get("materialType", "lit") == "lit"
	var base_expr := ""
	var emissive_expr := ""
	var opacity_expr := ""
	var bump_expr := ""
	if links.has("baseColor"):
		base_expr = _node(String(links.baseColor))
	if links.has("emissive"):
		emissive_expr = _node(String(links.emissive))
	if links.has("opacity"):
		opacity_expr = _node(String(links.opacity))
	if lit and links.has("bump"):
		bump_expr = _node(String(links.bump))
		_declare("u_bump_height", "float", _f(material.get("bumpHeight", 0.0)), "bumpHeight")
	var base_color: Array = material.get("baseColor", [1, 1, 1, 1])
	var emissive: Array = material.get("emissive", [0, 0, 0])
	_declare("u_base", "vec4", "vec4(%s, %s, %s, %s)" % [_f(base_color[0]), _f(base_color[1]), _f(base_color[2]), _f(base_color[3] if base_color.size() > 3 else 1.0)], "baseColor")
	_declare("u_emissive", "vec3", _v3(emissive), "emissive")
	_declare("u_strength", "float", _f(material.get("emissiveStrength", 1.0)), "emissiveStrength")
	var rim: Dictionary = material.get("rim", {})
	var blend := String(material.get("alphaMode", "opaque"))
	var modes := PackedStringArray(["cull_disabled"])
	if not lit:
		modes.append("unshaded")
	if blend == "add":
		modes.append("blend_add")
		modes.append("depth_draw_never")
	elif blend == "blend":
		modes.append("blend_mix")
	var code := PackedStringArray()
	code.append("shader_type spatial;")
	code.append("render_mode %s;" % ", ".join(modes))
	code.append("varying vec3 v_obj;")
	if lit:
		code.append("varying vec3 v_view_normal;")
	for name in _declared:
		code.append(_declared[name])
	code.append(LIB)
	if lit:
		code.append("void vertex() {\n\tv_obj = VERTEX;\n\tv_view_normal = MODELVIEW_NORMAL_MATRIX * NORMAL;\n}")
	else:
		code.append("void vertex() {\n\tv_obj = VERTEX;\n}")
	code.append("void fragment() {")
	code.append("\tvec2 uv0 = UV;")
	for line in _body:
		code.append("\t" + line)
	var base_rgb := "u_base.rgb"
	var alpha := "u_base.a"
	if base_expr != "":
		base_rgb = "max(%s.rgb, vec3(0.0))" % base_expr
		alpha = "u_base.a * %s.a" % base_expr
	if opacity_expr != "":
		alpha = "(%s) * sk_luma(%s.rgb)" % [alpha, opacity_expr]
	var emission := "u_emissive * u_strength * %s" % _f(EMISSION_SCALE)
	if emissive_expr != "":
		emission = "max(%s.rgb, vec3(0.0)) * u_strength * %s" % [emissive_expr, _f(EMISSION_SCALE)]
	if not rim.is_empty():
		emission += " + %s * pow(max(1.0 - dot(NORMAL, VIEW), 0.0), max(%s, 0.001))" % [_v3(rim.get("color", [0, 0, 0])), _f(rim.get("power", 3.0))]
	if lit:
		code.append("\tfloat sk_n_len = length(v_view_normal);")
		code.append("\tvec3 sk_n = (sk_n_len > 1e-6) ? (v_view_normal / sk_n_len) : NORMAL;")
		code.append("\tif (dot(sk_n, VIEW) < 0.0) { sk_n = -sk_n; }")
		if bump_expr != "":
			code.append("\tNORMAL = sk_bump(sk_bump_luma(%s.rgb) * u_bump_height, VERTEX, sk_n);" % bump_expr)
		else:
			code.append("\tNORMAL = sk_n;")
	code.append("\tvec3 base_rgb = %s;" % base_rgb)
	code.append("\tvec3 emission_rgb = %s;" % emission)
	if lit:
		code.append("\tALBEDO = base_rgb;\n\tEMISSION = emission_rgb;")
	else:
		code.append("\tALBEDO = base_rgb + emission_rgb;")
	if blend != "opaque":
		code.append("\tALPHA = clamp(%s, 0.0, 1.0);" % alpha)
	if lit:
		code.append("\tROUGHNESS = %s;\n\tMETALLIC = %s;" % [_f(material.get("roughness", 0.5)), _f(material.get("metallic", 0.0))])
	code.append("}")
	var shader := Shader.new()
	shader.code = "\n".join(code)
	var result := ShaderMaterial.new()
	result.shader = shader
	for name in _textures:
		var index: int = _textures[name]
		if index >= 0 and index < _images.size():
			result.set_shader_parameter(name, _images[index])
	return {"material": result, "uniforms": _uniforms}


func _f(value: Variant) -> String:
	var text := str(float(value))
	if not text.contains(".") and not text.contains("e") and not text.contains("n"):
		text += ".0"
	return text


func _v3(value: Array) -> String:
	return "vec3(%s, %s, %s)" % [_f(value[0]), _f(value[1]), _f(value[2])]


func _ident(text: String) -> String:
	var out := ""
	for i in text.length():
		var c := text[i]
		var code := c.unicode_at(0)
		var ok := (code >= 48 and code <= 57) or (code >= 65 and code <= 90) or (code >= 97 and code <= 122) or c == "_"
		out += c if ok else "_"
	return out


func _declare(name: String, type: String, default: String, property: String) -> void:
	if _declared.has(name):
		return
	_declared[name] = "uniform %s %s = %s;" % [type, name, default]
	_uniforms[property] = {"name": name, "type": type}


func _node(id: String) -> String:
	if _vars.has(id):
		return _vars[id]
	var nodes: Dictionary = _material.get("nodes", {})
	var variable := "n_" + _ident(id)
	_vars[id] = variable
	if not nodes.has(id):
		_body.append("vec4 %s = vec4(1.0);" % variable)
		return variable
	var node: Dictionary = nodes[id]
	var inputs: Dictionary = node.get("inputs", {})
	var links: Dictionary = node.get("links", {})
	var type := String(node.get("type", ""))
	var ctx := {"id": id, "variable": variable, "inputs": inputs, "links": links}
	match type:
		"scenekit_color":
			_body.append("vec4 %s = vec4(%s, 1.0);" % [variable, _vec3(ctx, "color", [1, 1, 1])])
		"scenekit_image":
			_image(ctx)
		"scenekit_gradient_generator":
			_gradient_generator(ctx)
		"scenekit_gradient":
			_gradient(ctx)
		"mix":
			_mix(ctx)
		"scenekit_range":
			_range(ctx)
		"scenekit_color_correction":
			_color_correction(ctx)
		"scenekit_noise":
			_noise(ctx)
		_:
			_body.append("vec4 %s = vec4(1.0);" % variable)
	return variable


func _num(ctx: Dictionary, key: String, default: float) -> String:
	var name := "u_%s_%s" % [_ident(ctx.id), key]
	var value := float(ctx.inputs.get(key, default)) if typeof(ctx.inputs.get(key, default)) in [TYPE_FLOAT, TYPE_INT, TYPE_BOOL] else default
	_declare(name, "float", _f(value), "nodes/%s/inputs/%s" % [ctx.id, key])
	return name


func _vec3(ctx: Dictionary, key: String, default: Array) -> String:
	var name := "u_%s_%s" % [_ident(ctx.id), key]
	var value: Array = ctx.inputs.get(key, default)
	if value.size() < 3:
		value = default
	_declare(name, "vec3", _v3(value), "nodes/%s/inputs/%s" % [ctx.id, key])
	return name


func _linked(ctx: Dictionary, key: String) -> String:
	if ctx.links.has(key):
		return _node(String(ctx.links[key]))
	return ""


func _uv(ctx: Dictionary) -> String:
	var transform := _linked(ctx, "transform")
	if transform == "":
		return "uv0"
	var nodes: Dictionary = _material.get("nodes", {})
	var source: Dictionary = nodes.get(String(ctx.links["transform"]), {})
	var tctx := {"id": String(ctx.links["transform"]), "inputs": source.get("inputs", {}), "links": {}}
	return "sk_xf2(uv0, %s, %s, %s)" % [_vec3(tctx, "scale", [1, 1, 1]), _vec3(tctx, "rotation", [0, 0, 0]), _vec3(tctx, "translation", [0, 0, 0])]


func _image(ctx: Dictionary) -> void:
	var sampler := "tex_" + _ident(ctx.id)
	var texture: Dictionary = ctx.inputs.get("texture", {}) if typeof(ctx.inputs.get("texture")) == TYPE_DICTIONARY else {}
	var hints := PackedStringArray(["filter_linear_mipmap", "repeat_enable"])
	if ctx.inputs.get("colorSpace", "srgb") == "srgb":
		hints.insert(0, "source_color")
	if not _declared.has(sampler):
		_declared[sampler] = "uniform sampler2D %s : %s;" % [sampler, ", ".join(hints)]
		_textures[sampler] = int(texture.get("texture", -1))
	var power := _num(ctx, "power", 1.0)
	var invert := _num(ctx, "invert", 0.0)
	_body.append("vec4 %s = texture(%s, %s);" % [ctx.variable, sampler, _uv(ctx)])
	_body.append("%s.rgb = mix(%s.rgb, vec3(1.0) - %s.rgb, clamp(%s, 0.0, 1.0)) * %s;" % [ctx.variable, ctx.variable, ctx.variable, invert, power])


func _gradient_generator(ctx: Dictionary) -> void:
	var kind := {"radial": 1, "polygonal": 2}.get(String(ctx.inputs.get("gradientType", "linear")), 0) as int
	var mirror := String(ctx.inputs.get("repetitionMode", "clamp")) == "mirror"
	var repetition := _num(ctx, "repetition", 1.0)
	var gamma := _num(ctx, "gamma", 1.0)
	var invert := _num(ctx, "invert", 0.0)
	var sides := _num(ctx, "polygonSides", 5.0)
	var raw := "sk_gen(%s, %d, %s) * %s" % [_uv(ctx), kind, sides, repetition]
	var shaped := "1.0 - abs(mod(%s, 2.0) - 1.0)" % raw if mirror else "clamp(%s, 0.0, 1.0)" % raw
	_body.append("float g_%s = %s;" % [ctx.variable, shaped])
	_body.append("g_%s = pow(max(g_%s, 0.0), max(%s, 0.01));" % [ctx.variable, ctx.variable, gamma])
	_body.append("g_%s = mix(g_%s, 1.0 - g_%s, clamp(%s, 0.0, 1.0));" % [ctx.variable, ctx.variable, ctx.variable, invert])
	_body.append("vec4 %s = vec4(vec3(g_%s), 1.0);" % [ctx.variable, ctx.variable])


func _gradient(ctx: Dictionary) -> void:
	var source := _linked(ctx, "texture")
	var gradient: Dictionary = ctx.inputs.get("gradient", {}) if typeof(ctx.inputs.get("gradient")) == TYPE_DICTIONARY else {}
	var stops: Array = gradient.get("stops", [])
	var smooth := String(gradient.get("interpolation", "linear")) == "smooth"
	var sorted := stops.duplicate()
	sorted.sort_custom(func(a, b): return float(a.position) < float(b.position))
	var t: String = "t_" + ctx.variable
	_body.append("float %s = %s;" % [t, "sk_luma(%s.rgb)" % source if source != "" else "0.0"])
	if sorted.is_empty():
		_body.append("vec4 %s = vec4(vec3(%s), 1.0);" % [ctx.variable, t])
		return
	var first: Array = sorted[0].color
	var color_expr := _v3(first)
	for i in range(1, sorted.size()):
		var previous: Dictionary = sorted[i - 1]
		var current: Dictionary = sorted[i]
		var c: Array = current.color
		var f := "clamp((%s - %s) / max(%s - %s, 1e-6), 0.0, 1.0)" % [t, _f(previous.position), _f(current.position), _f(previous.position)]
		if smooth:
			f = "smoothstep(0.0, 1.0, %s)" % f
		color_expr = "mix(%s, %s, %s)" % [color_expr, _v3(c), f]
	_body.append("vec4 %s = vec4(%s, 1.0);" % [ctx.variable, color_expr])


func _mix(ctx: Dictionary) -> void:
	var background := _linked(ctx, "bg")
	var foreground := _linked(ctx, "fg")
	var amount_link := _linked(ctx, "mix")
	var bg_expr := background if background != "" else "vec4(%s, 1.0)" % _vec3(ctx, "bg", [0, 0, 0])
	var fg_expr := foreground if foreground != "" else "vec4(%s, 1.0)" % _vec3(ctx, "fg", [1, 1, 1])
	var amount := "sk_luma(%s.rgb)" % amount_link if amount_link != "" else _num(ctx, "mix", 1.0)
	var blended := "%s * %s" % [bg_expr, fg_expr] if String(ctx.inputs.get("blend", "mix")) == "multiply" else fg_expr
	_body.append("vec4 %s = mix(%s, %s, clamp(%s, 0.0, 1.0));" % [ctx.variable, bg_expr, blended, amount])


func _range(ctx: Dictionary) -> void:
	var source := _linked(ctx, "input")
	var x := "%s.rgb" % source if source != "" else "vec3(0.5)"
	var in_min := _num(ctx, "inputMin", 0.0)
	var in_max := _num(ctx, "inputMax", 1.0)
	var out_min := _num(ctx, "outputMin", 0.0)
	var out_max := _num(ctx, "outputMax", 1.0)
	var span := "max(abs(%s - %s), 1e-6) * sign(%s - %s + 1e-9)" % [in_max, in_min, in_max, in_min]
	var t := "((%s - vec3(%s)) / (%s))" % [x, in_min, span]
	var shaped := "smoothstep(vec3(0.0), vec3(1.0), %s)" % t if String(ctx.inputs.get("interpolation", "linear")) == "smoothstep" else ("clamp(%s, vec3(0.0), vec3(1.0))" % t if ctx.inputs.get("clamp", false) else t)
	_body.append("vec4 %s = vec4(mix(vec3(%s), vec3(%s), %s), 1.0);" % [ctx.variable, out_min, out_max, shaped])


func _color_correction(ctx: Dictionary) -> void:
	var source := _linked(ctx, "input")
	var x := "%s.rgb" % source if source != "" else "vec3(1.0)"
	var brightness := _num(ctx, "brightness", 1.0)
	var contrast := _num(ctx, "contrast", 0.0)
	var gamma := _num(ctx, "gamma", 1.0)
	var gain := _num(ctx, "gain", 1.0)
	var exposure := _num(ctx, "exposure", 0.0)
	var saturation := _num(ctx, "saturation", 1.0)
	var invert := _num(ctx, "invert", 0.0)
	var mask := _num(ctx, "mask", 1.0)
	var v: String = "cc_" + ctx.variable
	_body.append("vec3 %s = %s * %s;" % [v, x, brightness])
	_body.append("%s = mix(%s, vec3(1.0) - %s, clamp(%s, 0.0, 1.0));" % [v, v, v, invert])
	_body.append("float %s_max = max(%s.r, max(%s.g, %s.b));" % [v, v, v, v])
	_body.append("%s = mix(vec3(%s_max), %s, max(%s, 0.0));" % [v, v, v, saturation])
	_body.append("%s = (pow(max(%s, vec3(0.0)), vec3(1.0 / max(%s, 0.01))) - vec3(0.5)) * (1.0 + %s) + vec3(0.5);" % [v, v, gamma, contrast])
	_body.append("%s *= %s * exp2(%s);" % [v, gain, exposure])
	_body.append("vec4 %s = vec4(mix(%s, %s, clamp(%s, 0.0, 1.0)), 1.0);" % [ctx.variable, x, v, mask])


func _noise(ctx: Dictionary) -> void:
	var octaves := _num(ctx, "octaves", 1.0)
	var omega := _num(ctx, "omega", 0.5)
	var lacunarity := _num(ctx, "lacunarity", 2.0)
	var gamma := _num(ctx, "gamma", 1.0)
	var contrast := _num(ctx, "contrast", 0.0)
	var invert := _num(ctx, "invert", 0.0)
	var power := _num(ctx, "power", 1.0)
	var phase := _num(ctx, "phase", 0.0)
	var v: String = "nz_" + ctx.variable
	_body.append("float %s = sk_fbm(v_obj + vec3(0.0, 0.0, %s), %s, %s, %s);" % [v, phase, octaves, omega, lacunarity])
	_body.append("%s = (pow(clamp(%s, 0.0, 1.0), max(%s, 0.01)) - 0.5) * (1.0 + %s) + 0.5;" % [v, v, gamma, contrast])
	_body.append("vec4 %s = vec4(vec3(mix(%s, 1.0 - %s, clamp(%s, 0.0, 1.0)) * %s), 1.0);" % [ctx.variable, v, v, invert, power])
