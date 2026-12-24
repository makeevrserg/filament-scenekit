"""Adds fleece shells around the body and the head: one mesh per part, shells ordered from the skin outwards."""
import json, sys
from pathlib import Path
import bpy

a = sys.argv[sys.argv.index("--") + 1:]
src, cfg_file, tex, out = a[:4]
cfg = json.loads(Path(cfg_file).read_text())
bpy.ops.wm.open_mainfile(filepath=src)
m = bpy.data.materials.new("SheepFur")
t = m.node_tree; bs = next(x for x in t.nodes if x.type == "BSDF_PRINCIPLED")
q = t.nodes.new("ShaderNodeTexImage"); q.image = bpy.data.images.load(f"{tex}/sheep_fur.png")
t.links.new(q.outputs[0], bs.inputs["Base Color"]); t.links.new(q.outputs[1], bs.inputs["Alpha"])
bs.inputs["Roughness"].default_value = 1; bs.inputs["Specular IOR Level"].default_value = 0
for part in ("Body", "Head"):
    base = bpy.data.objects[part]
    shells = []
    for k, off in enumerate(cfg["shells"]):
        o = base.copy(); o.data = base.data.copy(); bpy.context.collection.objects.link(o)
        bpy.ops.object.select_all(action="DESELECT"); o.select_set(True); bpy.context.view_layer.objects.active = o
        for kind, kw in (("DISPLACE", {"strength": off, "mid_level": 0.0, "direction": "NORMAL"}),):
            d = o.modifiers.new("m", kind)
            for n, v in kw.items():
                setattr(d, n, v)
            bpy.ops.object.modifier_apply(modifier=d.name)
        for d in o.data.uv_layers.active.data:
            d.uv = (d.uv[0] * 0.5 + 0.5 * (k % 2), d.uv[1] * 0.5 + 0.5 * (1 - k // 2))
        o.data.materials.clear(); o.data.materials.append(m)
        shells.append(o)
    bpy.ops.object.select_all(action="DESELECT")
    for o in shells:
        o.select_set(True)
    bpy.context.view_layer.objects.active = shells[0]
    bpy.ops.object.join()
    shells[0].name = shells[0].data.name = part + "Fur"
    shells[0].parent = base; shells[0].matrix_parent_inverse = base.matrix_world.inverted()
    print("FUR", part, sum(len(f.vertices) - 2 for f in shells[0].data.polygons))
bpy.ops.wm.save_as_mainfile(filepath=out)
