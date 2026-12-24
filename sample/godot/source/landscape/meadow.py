import bpy, sys, math, random
import numpy as np
from mathutils import Vector
argv = sys.argv[sys.argv.index("--") + 1:]
PASS, SCALE, SAMPLES, OUT = argv[0], float(argv[1]), int(argv[2]), argv[3]
random.seed(7); rng = np.random.default_rng(7)
CAM_H, PITCH, VFOV = 2.76, math.radians(0.6), math.radians(42.6)
W, H, WIDE = 1080, 2341, 1.5

def height(x, d):
    x = np.asarray(x, float); d = np.asarray(d, float)
    u = np.clip((d - 20.0) / 30.0, 0, 3)
    near = np.clip((14.0 - d) / 10.0, 0, 1); near = near * near * (3 - 2 * near)
    crest = np.maximum(0, d - 45.0)
    mound = np.exp(-((d - 7.0) / 3.0) ** 2) * (0.10 + 0.16 * np.clip(x, -3, 4) / 4 + 0.10 * np.sin(x * 1.1 + 0.6))
    return mound + 0.15 + u * u * (3.85 - 0.10 * x) - 0.025 * crest ** 2 + 1.1 * near + 0.10 * np.sin(x * 0.35 + d * 0.22) * np.clip((d - 14) / 10, 0, 1)

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.render.engine = 'CYCLES'
prefs = bpy.context.preferences.addons['cycles'].preferences
prefs.compute_device_type = 'METAL'; prefs.get_devices()
for dev in prefs.devices: dev.use = True
sc.cycles.device = 'GPU'; sc.cycles.samples = SAMPLES; sc.cycles.use_denoising = True
sc.cycles.max_bounces = 6; sc.cycles.transparent_max_bounces = 16
sc.view_settings.view_transform = 'Standard'
sc.render.film_transparent = True
sc.render.resolution_x = int(W * WIDE); sc.render.resolution_y = H
sc.render.resolution_percentage = int(100 * SCALE)
sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'; sc.render.image_settings.color_depth = '16'
cam = bpy.data.cameras.new('cam'); co = bpy.data.objects.new('cam', cam); sc.collection.objects.link(co); sc.camera = co
co.location = (0, 0, CAM_H); co.rotation_euler = (math.pi / 2 + PITCH, 0, 0)
cam.sensor_fit = 'VERTICAL'; cam.angle = VFOV; cam.clip_end = 2000
cam.dof.use_dof = True; cam.dof.focus_distance = 27.0
cam.dof.aperture_fstop = (cam.lens / 1000.0) / 0.13

def link(o, col=None): (col or sc.collection).objects.link(o); return o
def nodes(name):
    m = bpy.data.materials.new(name); m.use_nodes = True; t = m.node_tree; t.nodes.clear(); return m, t
def N(t, kind, **kw):
    n = t.nodes.new(kind)
    for k, v in kw.items(): setattr(n, k, v)
    return n

sun = bpy.data.lights.new('sun', 'SUN'); sun.energy = 11.0; sun.angle = math.radians(1.0); sun.color = (1.0, 0.82, 0.52)
so = link(bpy.data.objects.new('sun', sun)); el = math.radians(14)
to_sun = Vector((0.80 * math.cos(el), 0.42 * math.cos(el), math.sin(el))).normalized()
so.rotation_euler = to_sun.to_track_quat('Z', 'Y').to_euler()
wd = bpy.data.worlds.new('w'); sc.world = wd; wd.use_nodes = True
bg = next(n for n in wd.node_tree.nodes if n.type == 'BACKGROUND'); bg.inputs[0].default_value = (0.46, 0.56, 0.86, 1); bg.inputs[1].default_value = 0.62

MM = argv[-1]; HUE = .022
def image(t, file, vec, data=False, box=False):
    n = N(t, 'ShaderNodeTexImage'); n.image = bpy.data.images.load(f'{MM}/{file}', check_existing=True)
    if data: n.image.colorspace_settings.name = 'Non-Color'
    if box: n.projection = 'BOX'; n.projection_blend = .3
    t.links.new(vec, n.inputs[0]); return n.outputs[0]
def ranged(t, v, lo, hi, a, b):
    n = N(t, 'ShaderNodeMapRange'); t.links.new(v, n.inputs[0])
    for i, x in enumerate((lo, hi, a, b)): n.inputs[i + 1].default_value = x
    return n.outputs[0]
def world_vec(t, scale):
    geo = N(t, 'ShaderNodeNewGeometry'); mp = N(t, 'ShaderNodeMapping'); mp.inputs['Scale'].default_value = scale
    t.links.new(geo.outputs['Position'], mp.inputs['Vector']); return mp.outputs[0]
def leaf_mat(name, tex, trans, gain, patches=True):
    m, t = nodes(name); L = t.links.new
    out = N(t, 'ShaderNodeOutputMaterial'); uv = N(t, 'ShaderNodeUVMap'); col = image(t, tex + '_albedo.png', uv.outputs[0])
    info = N(t, 'ShaderNodeObjectInfo'); hsv = N(t, 'ShaderNodeHueSaturation'); L(col, hsv.inputs['Color'])
    v = ranged(t, info.outputs['Random'], 0, 1, .72 * gain, 1.25 * gain)
    if patches:
        light = ranged(t, image(t, 'woolg_sward_heightmap.png', world_vec(t, (.035, .055, 0)), True), .36, .60, .50, 1.3)
        q = N(t, 'ShaderNodeMath', operation='MULTIPLY'); L(v, q.inputs[0]); L(light, q.inputs[1]); v = q.outputs[0]
    L(v, hsv.inputs['Value']); hsv.inputs['Hue'].default_value = .5 + (HUE if patches else 0)
    d = N(t, 'ShaderNodeBsdfDiffuse'); tr = N(t, 'ShaderNodeBsdfTranslucent'); mx = N(t, 'ShaderNodeMixShader'); mx.inputs[0].default_value = trans
    for s in (d, tr): L(hsv.outputs[0], s.inputs[0])
    L(d.outputs[0], mx.inputs[1]); L(tr.outputs[0], mx.inputs[2]); L(mx.outputs[0], out.inputs[0]); return m
def ground_mat():
    m, t = nodes('ground'); out = N(t, 'ShaderNodeOutputMaterial'); d = N(t, 'ShaderNodeBsdfDiffuse')
    t.links.new(image(t, 'woolg_sward_albedo.png', world_vec(t, (.5, .5, .5)), box=True), d.inputs[0]); t.links.new(d.outputs[0], out.inputs[0]); return m
def flat_mat(name, col):
    m, t = nodes(name); out = N(t, 'ShaderNodeOutputMaterial'); d = N(t, 'ShaderNodeBsdfDiffuse')
    d.inputs[0].default_value = (*col, 1); t.links.new(d.outputs[0], out.inputs[0]); return m

GRASS = leaf_mat('grass', 'woolg_blade', 0.45, 2.1)
GROUND = ground_mat(); WHITE = leaf_mat('petal', 'woolg_petal', 0.35, 2.6, False); YOLK = flat_mat('yolk', (0.85, 0.50, 0.06)); STEM = flat_mat('stem', (0.05, 0.12, 0.02))

def blade(verts, faces, uvs, x, y, h, w, yaw, lean, curve, hue):
    segs = 4; base = len(verts); cx, sx = math.cos(yaw), math.sin(yaw); la = yaw + math.pi / 2 + random.uniform(-.5, .5)
    lx, ly = math.cos(la), math.sin(la)
    for i in range(segs + 1):
        t = i / segs; off = lean * t + curve * t * t; ww = w * (1 - t ** 1.6) * 0.5 + 0.0006
        z = h * t * (1 - 0.28 * (lean + curve) ** 2 * t)
        verts.append((x + lx * off * h - cx * ww, y + ly * off * h - sx * ww, z)); verts.append((x + lx * off * h + cx * ww, y + ly * off * h + sx * ww, z))
    for i in range(segs):
        a = base + 2 * i; faces.append((a, a + 1, a + 3, a + 2))
        a0, a1 = hue * .95, hue * .95 + .05; v0, v1 = .02 + .96 * i / segs, .02 + .96 * (i + 1) / segs; uvs += [(a0, v0), (a1, v0), (a1, v1), (a0, v1)]
def mesh_of(name, v, f, u, mat):
    me = bpy.data.meshes.new(name); me.from_pydata(v, [], f); lay = me.uv_layers.new(name='UVMap'); lay.data.foreach_set('uv', np.array(u, 'f').ravel()); me.materials.append(mat); me.update(); return me
def clump(name, n, r, hmin, hmax, w):
    v, f, u = [], [], []
    for _ in range(n):
        a = random.uniform(0, 6.283); q = r * math.sqrt(random.random())
        blade(v, f, u, q * math.cos(a), q * math.sin(a), random.uniform(hmin, hmax), w * random.uniform(.7, 1.3), random.uniform(0, 3.14), random.uniform(.05, .45), random.uniform(.05, .55), random.random())
    return mesh_of(name, v, f, u, GRASS)
def daisy(name, stem):
    v, f, u, mi = [], [], [], []
    tilt = random.uniform(-.35, .35); ca, sa = math.cos(tilt), math.sin(tilt)
    def P(x, y, z): return (x, y * ca - z * sa, stem + y * sa + z * ca)
    n = 11; R = 0.047
    for i in range(n):
        a = 6.283 * i / n; b = 0.23; k = len(v)
        for rr, da, z in ((.012, -b * .4, 0), (R * .75, -b, .006), (R, 0, .002), (R * .75, b, .006), (.012, b * .4, 0)):
            v.append(P(rr * math.cos(a + da), rr * math.sin(a + da), z))
        f.append(tuple(range(k, k + 5))); mi.append(0)
    k = len(v); v.append(P(0, 0, .014)); 
    for i in range(8): v.append(P(.016 * math.cos(6.283 * i / 8), .016 * math.sin(6.283 * i / 8), .006))
    for i in range(8): f.append((k, k + 1 + i, k + 1 + (i + 1) % 8)); mi.append(1)
    k = len(v); v += [(-.003, 0, 0), (.003, 0, 0), (.003, 0, stem), (-.003, 0, stem)]; f.append((k, k + 1, k + 2, k + 3)); mi.append(2)
    me = bpy.data.meshes.new(name); me.from_pydata(v, [], f); lay = me.uv_layers.new(name='UVMap')
    for q, face in enumerate(me.polygons):
        for w, li in enumerate(face.loop_indices): lay.data[li].uv = ((q * .09 + (.0, -.03, 0, .03, .0)[w % 5]) % 1, (.05, .8, .97, .8, .05)[w % 5])
    for m in (WHITE, YOLK, STEM): me.materials.append(m)
    me.polygons.foreach_set('material_index', mi); me.update(); return me

def scatter(name, meshes, pts, scale, tilt=0.12, face=None):
    col = bpy.data.collections.new(name)
    for k, me in enumerate(meshes): col.objects.link(bpy.data.objects.new(f'{name}_{k}', me))
    pm = bpy.data.meshes.new(name + '_pts'); pm.from_pydata(pts, [], [])
    ob = link(bpy.data.objects.new(name + '_pts', pm))
    n = len(pts)
    a = pm.attributes.new('rot', 'FLOAT_VECTOR', 'POINT'); r = np.stack([rng.normal(0, tilt, n), rng.normal(0, tilt, n), rng.uniform(0, 6.283, n)], 1)
    if face is not None: r[:, 0] += face; r[:, 2] = rng.normal(0, .7, n)
    a.data.foreach_set('vector', r.astype('f').ravel())
    a = pm.attributes.new('scl', 'FLOAT', 'POINT'); a.data.foreach_set('value', np.asarray(scale, 'f'))
    ng = bpy.data.node_groups.new(name, 'GeometryNodeTree'); ng.interface.new_socket('Geometry', in_out='INPUT', socket_type='NodeSocketGeometry'); ng.interface.new_socket('Geometry', in_out='OUTPUT', socket_type='NodeSocketGeometry')
    gi = ng.nodes.new('NodeGroupInput'); go = ng.nodes.new('NodeGroupOutput'); ip = ng.nodes.new('GeometryNodeInstanceOnPoints'); ci = ng.nodes.new('GeometryNodeCollectionInfo')
    ci.inputs[0].default_value = col; ci.inputs[1].default_value = True; ci.inputs[2].default_value = True
    ri = ng.nodes.new('FunctionNodeRandomValue'); ri.data_type = 'INT'
    [s for s in ri.inputs if s.type == 'INT'][0].default_value = 0; [s for s in ri.inputs if s.type == 'INT'][1].default_value = len(meshes) - 1
    ar = ng.nodes.new('GeometryNodeInputNamedAttribute'); ar.data_type = 'FLOAT_VECTOR'; ar.inputs[0].default_value = 'rot'
    ax = ng.nodes.new('GeometryNodeInputNamedAttribute'); ax.data_type = 'FLOAT'; ax.inputs[0].default_value = 'scl'
    L = ng.links.new
    e2r = ng.nodes.new('FunctionNodeEulerToRotation'); L(ar.outputs[0], e2r.inputs[0])
    L(gi.outputs[0], ip.inputs['Points']); L(ci.outputs[0], ip.inputs['Instance']); ip.inputs['Pick Instance'].default_value = True
    L([s for s in ri.outputs if s.type == 'INT'][0], ip.inputs['Instance Index']); L(e2r.outputs[0], ip.inputs['Rotation']); L(ax.outputs[0], ip.inputs['Scale']); L(ip.outputs[0], go.inputs[0])
    md = ob.modifiers.new('s', 'NODES'); md.node_group = ng

RANGES = {'tuft': (30.0, 31.0), 'meadow': (9.0, 54.0), 'fgA': (5.6, 9.0), 'fgB': (3.6, 5.6), 'fgC': (2.0, 3.6), 'all': (2.0, 54.0)}
d0, d1 = RANGES[PASS]
if PASS == 'tuft':
    k = int(argv[4]); random.seed(100 + k); rng = np.random.default_rng(100 + k); bg.inputs[1].default_value = 0.5
    ms = [clump(f'tc{i}', 40, .20, .16, .40, .016) for i in range(5)] + [clump(f'tt{i}', 14, .14, .34, .66, .018) for i in range(3)]
    for i in range(34):
        x = rng.uniform(-1, 1); o = link(bpy.data.objects.new('t', ms[rng.integers(len(ms))])); e = 1 - abs(x) ** 3 * .55
        o.location = (x * .95, rng.uniform(-.22, .22), 0); o.rotation_euler = (0, 0, rng.uniform(0, 6.28)); o.scale = [e * rng.uniform(.8, 1.2)] * 3
    for i in range(3 + k):
        o = link(bpy.data.objects.new('f', daisy('d', rng.uniform(.30, .48)))); o.location = (rng.uniform(-.85, .85), -.2, 0); o.rotation_euler = (rng.normal(0, .15), rng.normal(0, .15), rng.uniform(0, 6))
    cam.type = 'ORTHO'; cam.sensor_fit = 'HORIZONTAL'; cam.ortho_scale = 3.0; cam.dof.use_dof = False; co.location = (0, -20, .50 + 20 * math.tan(.05)); co.rotation_euler = (math.pi / 2 - .05, 0, 0)
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = 768, 288, 100
    sc.render.filepath = OUT; bpy.ops.render.render(write_still=True); sys.exit(0)
def half(d): return d * math.tan(VFOV / 2) * W / H * WIDE + 1.2
gx, gd = np.meshgrid(np.linspace(-30, 30, 121), np.linspace(d0, d1, 160)); gz = height(gx, gd)
v = np.stack([gx, gd, gz], -1).reshape(-1, 3).tolist(); f = [(r * 121 + c, r * 121 + c + 1, (r + 1) * 121 + c + 1, (r + 1) * 121 + c) for r in range(159) for c in range(120)]
me = bpy.data.meshes.new('g'); me.from_pydata(v, [], f); me.materials.append(GROUND); link(bpy.data.objects.new('g', me))

def pts_in(density, a, b, keep=None):
    out = []
    for lo in np.arange(a, b, 1.0):
        hi = min(b, lo + 1.0); hw = half(hi); n = rng.poisson(density(0.5 * (lo + hi)) * 2 * hw * (hi - lo))
        x = rng.uniform(-hw, hw, n); d = rng.uniform(lo, hi, n)
        if keep is not None: k = keep(x, d); x, d = x[k], d[k]
        out.append(np.stack([x, d, height(x, d) - 0.02], 1))
    return np.concatenate(out)
clumps = [clump(f'c{i}', 40, .30, .22, .58, .030) for i in range(9)]
talls = [clump(f't{i}', 14, .18, .55, 1.05, .034) for i in range(6)]
p = pts_in(lambda d: 10 if d > 12 else 20, d0, d1); scatter('grass', clumps, p.tolist(), rng.uniform(.75, 1.3, len(p)))
patch = lambda x, d: rng.random(len(x)) < 0.5 + 0.5 * np.sin(x * .9 + 1.3 * np.sin(d * .5)) * np.sin(d * .7 + x * .3)
p = pts_in(lambda d: 3.0, d0, d1, patch); scatter('tall', talls, p.tolist(), rng.uniform(.7, 1.25, len(p)))
def band(x, d):
    u = np.exp(-((d - 25.5) / 5.0) ** 2) + 0.9 * (d < 12) + 0.30 * np.exp(-((d - 49.0) / 1.6) ** 2) + 0.05
    n = 0.5 + 0.5 * np.sin(x * .8 + 2 * np.sin(d * .35)) * np.cos(d * .55 - x * .25)
    return rng.random(len(x)) < u * (.35 + .75 * n)
stems = [daisy(f'd{i}', random.uniform(.40, .56)) for i in range(8)]
p = pts_in(lambda d: 13.0 if d > 12 else 26.0, d0, d1, band); scatter('daisy', stems, p.tolist(), rng.uniform(1.05, 1.65, len(p)) * np.interp(p[:, 1], [2, 4, 9, 13], [.42, .62, .9, 1]), 0.20, .26)
sc.render.filepath = OUT; bpy.ops.render.render(write_still=True)
print('DONE', len(p))
