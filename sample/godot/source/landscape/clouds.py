import bpy, sys, math
import numpy as np
import openvdb as vdb
argv = sys.argv[sys.argv.index("--") + 1:]
NAME, RX, RY, SAMPLES, OUT = argv[0], int(argv[1]), int(argv[2]), int(argv[3]), argv[4]
# (centre x, z, depth, radius); the picture plane is x right, z up, both in units of the card half width
SHAPES = {
 'cloudL': dict(half=(1.0, 0.5), vox=0.0062, base=-0.36, seed=3, kids=3, erode=0.058, dens=17, s=[(-.68,-.24,0,.19),(-.56,-.20,0,.24),(-.36,-.22,.02,.25),(-.14,-.20,0,.28),(.10,-.18,0,.30),(.34,-.20,0,.28),(.56,-.24,0,.23),(.78,-.28,0,.15),(-.38,-.04,0,.20),(-.12,.06,.02,.24),(.10,.14,0,.25),(.28,.06,0,.24),(.44,-.08,0,.20)]),
 'cloudR': dict(half=(1.0, 0.5), vox=0.0062, base=-0.37, seed=11, kids=3, erode=0.058, dens=17, s=[(-.66,-.23,0,.20),(-.52,-.17,0,.25),(-.38,-.14,0,.28),(-.14,-.20,0,.27),(.10,-.18,0,.30),(.34,-.18,0,.30),(.58,-.22,0,.26),(.80,-.27,0,.16),(-.28,-.06,0,.20),(-.04,.04,.02,.22),(.16,.14,0,.24),(.34,.13,0,.24),(.54,.0,0,.23)]),
 'puff':   dict(half=(1.0, 1.0), vox=0.011, base=-9, seed=5, kids=3, erode=0.085, dens=20, s=[(0,.0,0,.46),(-.34,-.14,0,.28),(.36,-.12,0,.28),(.10,.34,0,.27),(-.24,.26,0,.24)]),
 'lobeA':  dict(half=(1.0, 1.0), vox=0.011, base=-9, seed=21, kids=3, erode=0.12, dens=11, s=[(-.10,-.05,0,.42),(.26,-.14,0,.31),(.10,.26,0,.30),(-.38,.12,0,.27),(.40,.16,0,.22)]),
 'lobeB':  dict(half=(1.0, 1.0), vox=0.011, base=-9, seed=34, kids=3, erode=0.13, dens=10, s=[(.05,-.12,0,.40),(-.22,.14,0,.33),(.26,.20,0,.30),(.42,-.08,0,.22),(-.42,-.16,0,.22)]),
}
P = SHAPES[NAME]; rng = np.random.default_rng(P['seed'])
hx, hz = P['half']; hy = 0.55 * min(1.0, hz * 1.4); vx = P['vox']
n = [int(2 * a / vx) for a in (hx, hy, hz)]
ax = [np.linspace(-a, a, k, dtype='f') for a, k in zip((hx, hy, hz), n)]
sdf = np.full(n, 9.0, 'f')
sph = [(np.array([x, y, z]), r, 0) for x, z, y, r in P['s']]; todo = list(sph)
while todo:
    c, r, g = todo.pop()
    if g >= P['kids'] - 1: continue
    for _ in range(13 if g == 0 else 6):
        v = rng.normal(size=3); v /= np.linalg.norm(v)
        if v[2] < -0.25: continue
        rr = r * rng.uniform(.40, .66); q = (c + v * r * rng.uniform(.62, .90), rr, g + 1); sph.append(q); todo.append(q)
for c, r, g in sph:
    pad = r + 0.10; sl = []
    for i in range(3): lo, hi = np.searchsorted(ax[i], [c[i] - pad, c[i] + pad]); sl.append(slice(lo, hi))
    X, Y, Z = np.ix_(ax[0][sl[0]], ax[1][sl[1]], ax[2][sl[2]])
    d = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2) - r
    sdf[tuple(sl)] = np.minimum(sdf[tuple(sl)], d)
def noise(freq):
    k = [int(2 * a * freq) + 3 for a in (hx, hy, hz)]; lat = rng.random(k).astype('f'); idx = []; fr = []
    for i in range(3):
        t = (ax[i] + (hx, hy, hz)[i]) * freq; j = np.minimum(t.astype(int), k[i] - 2); f = t - j; idx.append(j); fr.append((f * f * (3 - 2 * f)).astype('f'))
    out = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                w = [(fr[0] if a else 1 - fr[0])[:, None, None], (fr[1] if b else 1 - fr[1])[None, :, None], (fr[2] if c else 1 - fr[2])[None, None, :]]
                out = out + lat[np.ix_(idx[0] + a, idx[1] + b, idx[2] + c)] * w[0] * w[1] * w[2]
    return out
fb = sum(noise(f) * a for f, a in ((5, .42), (11, .27), (23, .18), (47, .13)))
e = P['erode']; field = sdf + (fb - 0.42) * 4 * e
Z = ax[2][None, None, :]
field = np.maximum(field, (P['base'] - Z) + (noise(9) - .5) * 0.09)
dens = np.round(np.clip(-field / (e * 1.1), 0, 1) ** 1.3 * P['dens'] * 8) / 8
grid = vdb.FloatGrid(); grid.copyFromArray(dens.astype('f'), tolerance=0.01); grid.name = 'density'; grid.saveFloatAsHalf = True
grid.transform = vdb.createLinearTransform(voxelSize=vx); grid.gridClass = vdb.GridClass.FOG_VOLUME
path = OUT + '.vdb'; vdb.write(path, grids=[grid])

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene; sc.render.engine = 'CYCLES'
pr = bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type = 'METAL'; pr.get_devices()
for d in pr.devices: d.use = True
sc.cycles.device = 'GPU'; sc.cycles.samples = SAMPLES; sc.cycles.use_denoising = True; sc.cycles.volume_bounces = 14; sc.cycles.max_bounces = 16
sc.view_settings.view_transform = 'Standard'; sc.render.film_transparent = True
sc.render.resolution_x, sc.render.resolution_y = RX, RY
sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'; sc.render.image_settings.color_depth = '16'
bpy.ops.object.volume_import(filepath=path); ob = bpy.context.object; ob.location = (-hx, -hy, -hz)
m = bpy.data.materials.new('v'); m.use_nodes = True; t = m.node_tree; t.nodes.clear()
o = t.nodes.new('ShaderNodeOutputMaterial'); p = t.nodes.new('ShaderNodeVolumePrincipled'); p.inputs['Density'].default_value = 1.0; p.inputs['Anisotropy'].default_value = 0.25; p.inputs['Color'].default_value = (.985, .98, .975, 1)
t.links.new(p.outputs[0], o.inputs['Volume']); ob.data.materials.append(m)
from mathutils import Vector
s = bpy.data.lights.new('s', 'SUN'); s.energy = float(argv[5]) if len(argv) > 5 else 4.4; s.color = (1, .88, .74); s.angle = .03; so = bpy.data.objects.new('s', s); sc.collection.objects.link(so)
so.rotation_euler = Vector((0.62, -0.42, 0.70)).to_track_quat('Z', 'Y').to_euler()
w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; b = next(x for x in w.node_tree.nodes if x.type == 'BACKGROUND'); b.inputs[0].default_value = (.80, .74, .76, 1); b.inputs[1].default_value = 0.80
cd = bpy.data.cameras.new('c'); cd.type = 'ORTHO'; cd.ortho_scale = 2 * max(hx, hz); co = bpy.data.objects.new('c', cd); sc.collection.objects.link(co); sc.camera = co
co.location = (0, -10, 0); co.rotation_euler = (math.pi / 2, 0, 0)
sc.render.filepath = OUT; bpy.ops.render.render(write_still=True)
