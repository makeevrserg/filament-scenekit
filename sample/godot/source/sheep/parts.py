"""Cuts the TRELLIS scan into sheep parts and gives each one a QuadriFlow topology."""
import json, math, sys
from pathlib import Path
import bpy
from mathutils import Vector

a = sys.argv[sys.argv.index("--") + 1:]
scan, cfg_file, out = a[0], a[1], a[2]
cfg = json.loads(Path(cfg_file).read_text())


def only(o):
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o


def dup(o, name):
    c = o.copy(); c.data = o.data.copy(); c.name = c.data.name = name
    bpy.context.collection.objects.link(c)
    return c


def mod(o, kind, **kw):
    only(o)
    m = o.modifiers.new("m", kind)
    for k, v in kw.items():
        setattr(m, k, v)
    bpy.ops.object.modifier_apply(modifier=m.name)


def box(center, size, tilt=0.0):
    bpy.ops.mesh.primitive_cube_add(size=1, location=center, rotation=(math.radians(tilt), 0, 0), scale=size)
    return bpy.context.object


def cut(o, b, op):
    mod(o, "BOOLEAN", object=b, operation=op, solver="EXACT")


def retopo(o, p, voxel=True):
    if voxel:
        mod(o, "REMESH", mode="VOXEL", voxel_size=p["voxel"])
    mod(o, "SMOOTH", factor=0.5, iterations=p["smooth"])
    high = dup(o, o.name + "_high")
    only(o)
    r = bpy.ops.object.quadriflow_remesh(mode="FACES", target_faces=p["quads"], use_mesh_symmetry=False, smooth_normals=False, seed=1)
    mod(o, "SHRINKWRAP", target=high, wrap_method="NEAREST_SURFACEPOINT")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=0.0001)
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.shade_smooth()
    quads = sum(len(f.vertices) == 4 for f in o.data.polygons)
    print("PART", o.name, r, "quads", quads, "of", len(o.data.polygons), "tris", sum(len(f.vertices) - 2 for f in o.data.polygons))


bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=scan)
s = next(o for o in bpy.context.scene.objects if o.type == "MESH")
s.name = "Solid"
only(s)
bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM")
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
k = cfg["length"] / s.dimensions.y
s.rotation_mode = "XYZ"
s.rotation_euler = (0, 0, math.pi)
s.scale = (k, k, k)
bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
low = [min((Vector(c)[i] for c in s.bound_box)) for i in range(3)]
high = [max((Vector(c)[i] for c in s.bound_box)) for i in range(3)]
s.location = (-(low[0] + high[0]) / 2, -(low[1] + high[1]) / 2, -low[2])
bpy.ops.object.transform_apply(location=True, rotation=False, scale=False)
mod(s, "REMESH", mode="VOXEL", voxel_size=cfg["voxel"])
print("SOLID", tuple(round(v, 3) for v in s.dimensions))

hc = cfg["head_cut"]
slab = box((0, 0, cfg["leg_top"] - 1), (3, 3, 2))
hb = box(hc["center"], hc["size"], hc["tilt_deg"])

body = dup(s, "Body")
cut(body, slab, "DIFFERENCE")
cut(body, hb, "DIFFERENCE")
retopo(body, cfg["parts"]["Body"])

head = dup(s, "Head")
cut(head, slab, "DIFFERENCE")
hb.location.y -= cfg["head_overlap"]
cut(head, hb, "INTERSECT")
retopo(head, cfg["parts"]["Head"])

legs = dup(s, "Legs")
cut(legs, slab, "INTERSECT")
only(legs)
bpy.ops.mesh.separate(type="LOOSE")
isl = sorted((o for o in bpy.context.selected_objects), key=lambda o: -len(o.data.vertices))
print("LEG ISLANDS", [len(o.data.vertices) for o in isl])
leg = max(isl, key=lambda o: o.dimensions.z)
for o in isl:
    if o is not leg:
        bpy.data.objects.remove(o)
leg.name = leg.data.name = "Leg"
retopo(leg, cfg["parts"]["Leg"])
for v in (leg, bpy.data.objects["Leg_high"]):
    only(v)
    v.scale.z = cfg["leg_stretch"]
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
c = sum((Vector(v) for v in leg.bound_box), Vector()) / 8
top = max(Vector(v).z for v in leg.bound_box)
for v in (leg, bpy.data.objects["Leg_high"]):
    v.location = (-c.x, -c.y, -top)
    only(v)
    bpy.ops.object.transform_apply(location=True, rotation=False, scale=False)
print("LEG", tuple(round(v, 3) for v in leg.dimensions))
for name, x, y in cfg["legs"]:
    o = leg.copy()
    o.name = "Leg_" + name
    o.location = (x, y, leg.dimensions.z)
    bpy.context.collection.objects.link(o)
bpy.data.objects.remove(leg)
for o in (slab, hb, s):
    bpy.data.objects.remove(o)
bpy.ops.wm.save_as_mainfile(filepath=out)
