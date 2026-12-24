"""Unwraps the sheep parts into one atlas and bakes the Material Maker maps on it."""
import json, sys
from pathlib import Path
import bpy
from mathutils import Vector

a = sys.argv[sys.argv.index("--") + 1:]
src, cfg_file, mm, out, outdir = a[:5]
cfg = json.loads(Path(cfg_file).read_text())
bpy.ops.wm.open_mainfile(filepath=src)
sc = bpy.context.scene
for o in [o for o in sc.objects if o.name.endswith("_high")]:
    bpy.data.objects.remove(o)
body, head = bpy.data.objects["Body"], bpy.data.objects["Head"]
legs = [o for o in sc.objects if o.name.startswith("Leg_")]
unique = [body, head, legs[0]]


def pick(objs):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]


GROUP = {
    "Body": lambda f: f.normal.z < -0.45,
    "Head": lambda f: 2 if f.normal.y < -0.8 else f.center.x > 0,
    "Leg": lambda f: 2 if abs(f.normal.z) > 0.8 else f.normal.y > 0,
}
for o in unique:
    me = o.data
    g = GROUP[o.name.split("_")[0]]
    side = {}
    for f in me.polygons:
        for k in f.edge_keys:
            side.setdefault(k, set()).add(int(g(f)))
    for e in me.edges:
        e.use_seam = len(side.get(tuple(sorted(e.vertices)), ())) > 1
    while me.uv_layers:
        me.uv_layers.remove(me.uv_layers[0])
    me.uv_layers.new(name="UVMap")
pick(unique)
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.select_all(action="SELECT")
bpy.ops.uv.unwrap(method="MINIMUM_STRETCH", margin=0.01, correct_aspect=True, no_flip=True)
bpy.ops.uv.average_islands_scale()
bpy.ops.uv.pack_islands(rotate=True, margin=0.012)
bpy.ops.object.mode_set(mode="OBJECT")


def material(name, zone):
    m = bpy.data.materials.new(name)
    t = m.node_tree; n = t.nodes; k = t.links
    n.clear()
    co = n.new("ShaderNodeTexCoord")

    def tex(file, scale, data=False):
        mp = n.new("ShaderNodeMapping"); mp.inputs["Scale"].default_value = (scale,) * 3
        im = n.new("ShaderNodeTexImage"); im.image = bpy.data.images.load(f"{mm}/{file}"); im.projection = "BOX"; im.projection_blend = 0.35
        if data:
            im.image.colorspace_settings.name = "Non-Color"
        k.new(co.outputs["Object"], mp.inputs[0]); k.new(mp.outputs[0], im.inputs[0])
        return im.outputs[0]

    def math(op, x, y, c=None):
        q = n.new("ShaderNodeMath"); q.operation = op; q.use_clamp = op in ("MULTIPLY", "SUBTRACT") and c is None
        for i, v in enumerate((x, y, c)):
            if v is None:
                continue
            if isinstance(v, (int, float)):
                q.inputs[i].default_value = v
            else:
                k.new(v, q.inputs[i])
        return q.outputs[0]

    def smooth(v, lo, hi):
        q = n.new("ShaderNodeMapRange"); q.interpolation_type = "SMOOTHSTEP"
        k.new(v, q.inputs[0]); q.inputs[1].default_value = lo; q.inputs[2].default_value = hi
        return q.outputs[0]

    def mix(f, x, y, mode="MIX"):
        q = n.new("ShaderNodeMix"); q.data_type = "RGBA"; q.blend_type = mode
        for s, v in ((q.inputs["Factor"], f), (q.inputs[6], x), (q.inputs[7], y)):
            if isinstance(v, (int, float)):
                s.default_value = v
            elif isinstance(v, (tuple, list)):
                s.default_value = (*v, 1)
            else:
                k.new(v, s)
        return q.outputs[2]

    wool, wh = tex("woolg_wool_albedo.png", cfg["wool_scale"]), tex("woolg_wool_heightmap.png", cfg["wool_scale"], True)
    skin, sh = tex("woolg_skin_albedo.png", cfg["skin_scale"]), tex("woolg_skin_heightmap.png", cfg["skin_scale"], True)
    p = n.new("ShaderNodeSeparateXYZ"); k.new(co.outputs["Object"], p.inputs[0])
    wool = mix(cfg["wool_contrast"], cfg["colors"]["wool"], wool)
    fleece = 1.0 if zone == "wool" else 0.0
    if zone == "wool":
        col, hgt = wool, wh
    elif zone == "leg":
        col, hgt = mix(1.0, skin, cfg["colors"]["leg"], "MULTIPLY"), sh
    else:
        f = cfg["face"]; wob = math("MULTIPLY_ADD", wh, 0.08, -0.04)
        y = math("ADD", p.outputs[1], wob, 0); z = math("ADD", p.outputs[2], wob, 0)
        face = math("MULTIPLY", smooth(y, f["y"] - f["soft"], f["y"] + f["soft"]), smooth(z, f["z"] + f["soft"], f["z"] - f["soft"]))
        tone = mix(smooth(p.outputs[1], cfg["nose_y"] - 0.03, cfg["nose_y"] + 0.025), cfg["colors"]["face"], cfg["colors"]["nose"])
        col = mix(face, wool, mix(1.0, skin, tone, "MULTIPLY"))
        fleece = math("SUBTRACT", 1.0, face)
        e = cfg["eye"]
        d = math("SQRT", math("ADD", math("POWER", math("SUBTRACT", p.outputs[1], e["y"], 0), 2, 0), math("POWER", math("SUBTRACT", p.outputs[2], e["z"], 0), 2, 0), 0), 0, 0)
        col = mix(smooth(d, e["r"] * 1.25, e["r"] * 0.85), col, (0.012, 0.009, 0.009))
        r = cfg["ear"]
        d = math("ADD", math("POWER", math("DIVIDE", math("SUBTRACT", p.outputs[1], r["y"], 0), r["ry"], 0), 2, 0), math("POWER", math("DIVIDE", math("SUBTRACT", p.outputs[2], r["z"], 0), r["rz"], 0), 2, 0), 0)
        col = mix(smooth(d, 1.3, 0.7), col, mix(1.0, skin, cfg["colors"]["ear"], "MULTIPLY"))
        hgt = mix(face, wh, sh)
    ao = n.new("ShaderNodeAmbientOcclusion"); ao.samples = 16; ao.inputs["Distance"].default_value = 0.35; ao.only_local = True
    shade = mix(cfg["ao"], (1, 1, 1), ao.outputs[0])
    col = mix(1.0, col, shade, "MULTIPLY")
    em = n.new("ShaderNodeEmission"); k.new(col, em.inputs[0])
    fl = n.new("ShaderNodeEmission")
    if isinstance(fleece, float):
        fl.inputs[0].default_value = (fleece,) * 3 + (1,)
    else:
        k.new(fleece, fl.inputs[0])
    bump = n.new("ShaderNodeBump"); bump.inputs["Strength"].default_value = cfg["bump"]; bump.inputs["Distance"].default_value = 0.012; k.new(hgt, bump.inputs["Height"])
    df = n.new("ShaderNodeBsdfDiffuse"); k.new(bump.outputs[0], df.inputs["Normal"])
    o = n.new("ShaderNodeOutputMaterial")
    return m, {"EMIT": em, "NORMAL": df, "FLEECE": fl}, o


mats = {}
for o, z in ((body, "wool"), (head, "head"), (legs[0], "leg")):
    mats[o.name] = material("bake_" + z, z)
    o.data.materials.clear(); o.data.materials.append(mats[o.name][0])
sc.render.engine = "CYCLES"; sc.cycles.samples = 24; sc.cycles.use_denoising = False
b = sc.render.bake; b.use_selected_to_active = False; b.margin = 9; b.margin_type = "EXTEND"
b.normal_space = "TANGENT"; b.normal_r, b.normal_g, b.normal_b = "POS_X", "POS_Y", "POS_Z"
sc.view_settings.view_transform = "Standard"
for kind, size, name in (("EMIT", cfg["size"], "sheep_albedo"), ("NORMAL", cfg["normal_size"], "sheep_normal"), ("FLEECE", cfg["normal_size"], "sheep_fleece")):
    img = bpy.data.images.new(name, size, size, alpha=False)
    img.colorspace_settings.name = "sRGB" if kind == "EMIT" else "Non-Color"
    for i, o in enumerate(unique):
        m, shader, om = mats[o.name]; t = m.node_tree
        t.links.new(shader[kind].outputs[0], om.inputs[0])
        q = t.nodes.new("ShaderNodeTexImage"); q.image = img; t.nodes.active = q
        pick([o]); b.use_clear = i == 0
        bpy.ops.object.bake(type="NORMAL" if kind == "NORMAL" else "EMIT")
    img.filepath_raw = f"{outdir}/{name}.png"; img.file_format = "PNG"; img.save()
final = bpy.data.materials.new("Sheep")
t = final.node_tree; bs = next(x for x in t.nodes if x.type == "BSDF_PRINCIPLED")
bs.inputs["Roughness"].default_value = 0.95; bs.inputs["Specular IOR Level"].default_value = 0.1
q = t.nodes.new("ShaderNodeTexImage"); q.image = bpy.data.images["sheep_albedo"]; t.links.new(q.outputs[0], bs.inputs["Base Color"])
q = t.nodes.new("ShaderNodeTexImage"); q.image = bpy.data.images["sheep_normal"]
nm = t.nodes.new("ShaderNodeNormalMap"); t.links.new(q.outputs[0], nm.inputs["Color"]); t.links.new(nm.outputs[0], bs.inputs["Normal"])
for o in unique:
    o.data.materials.clear(); o.data.materials.append(final)
piv = Vector(cfg["head_pivot"])
sc.cursor.location = piv
pick([head]); bpy.ops.object.origin_set(type="ORIGIN_CURSOR")
print("TRIS", {o.name: sum(len(f.vertices) - 2 for f in o.data.polygons) for o in [body, head, *legs]})
bpy.ops.wm.save_as_mainfile(filepath=out)
