import bpy, sys, math
import numpy as np
argv = sys.argv[sys.argv.index("--") + 1:]; OUT = argv[0]
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; rng = np.random.default_rng(4)
sc.render.engine = 'CYCLES'; sc.cycles.samples = 24; sc.cycles.use_denoising = False
sc.view_settings.view_transform = 'Standard'; sc.render.film_transparent = True
sc.render.resolution_x = 1620; sc.render.resolution_y = 2341; sc.render.image_settings.color_mode = 'RGBA'; sc.render.image_settings.color_depth = '16'
cam = bpy.data.cameras.new('c'); co = bpy.data.objects.new('c', cam); sc.collection.objects.link(co); sc.camera = co
co.location = (0, 0, 2.76); co.rotation_euler = (math.pi / 2 + math.radians(.6), 0, 0); cam.sensor_fit = 'VERTICAL'; cam.angle = math.radians(42.6); cam.clip_end = 3000
def vnoise(x, y, seed):
    r = np.random.default_rng(seed).random((256, 256)); i, j = np.floor(x).astype(int), np.floor(y).astype(int); f, g = x - i, y - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); a = lambda p, q: r[p % 256, q % 256]
    return (a(i, j) * (1 - f) + a(i + 1, j) * f) * (1 - g) + (a(i, j + 1) * (1 - f) + a(i + 1, j + 1) * f) * g
def fbm(x, y, seed, o=5): return sum(vnoise(x * 2 ** k, y * 2 ** k, seed + k) * .5 ** (k + 1) for k in range(o)) / (1 - .5 ** o)
lin = lambda c: ((np.asarray(c, float) / 255 + .055) / 1.055) ** 2.4
sm = lambda a, b, t: (lambda q: q * q * (3 - 2 * q))(np.clip((t - a) / (b - a), 0, 1))
F = 3278.0
from mathutils import Vector
MM = argv[1]
sc.cycles.samples = 96; sc.cycles.use_denoising = True
pr = bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type = 'METAL'; pr.get_devices()
for dev in pr.devices: dev.use = True
sc.cycles.device = 'GPU'
su = bpy.data.lights.new('s', 'SUN'); su.energy = 15.0; su.color = (1, .86, .60); su.angle = .06; so = bpy.data.objects.new('s', su); sc.collection.objects.link(so)
el = math.radians(21); so.rotation_euler = Vector((.62 * math.cos(el), .60 * math.cos(el), math.sin(el))).to_track_quat('Z', 'Y').to_euler()
w = bpy.data.worlds.new('w'); sc.world = w; bg = next(x for x in w.node_tree.nodes if x.type == 'BACKGROUND'); bg.inputs[0].default_value = (.60, .50, .84, 1); bg.inputs[1].default_value = 1.0
def grass(name, d, haze, amount, gain):
    m = bpy.data.materials.new(name); t = m.node_tree; t.nodes.clear(); L = t.links.new
    out = t.nodes.new('ShaderNodeOutputMaterial'); co = t.nodes.new('ShaderNodeNewGeometry')
    def tex(file, scale, data):
        mp = t.nodes.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = (scale / d, scale * .35 / d, scale * 1.4 / d); im = t.nodes.new('ShaderNodeTexImage'); im.image = bpy.data.images.load(f'{MM}/{file}', check_existing=True); im.projection = 'BOX'; im.projection_blend = .4
        if data: im.image.colorspace_settings.name = 'Non-Color'
        L(co.outputs['Position'], mp.inputs[0]); L(mp.outputs[0], im.inputs[0]); return im.outputs[0]
    hsv = t.nodes.new('ShaderNodeHueSaturation'); hsv.inputs['Value'].default_value = gain; hsv.inputs['Saturation'].default_value = .85; L(tex('woolg_sward_albedo.png', 9, False), hsv.inputs['Color'])
    bu = t.nodes.new('ShaderNodeBump'); bu.inputs['Distance'].default_value = d * .012; bu.inputs['Strength'].default_value = .14; L(tex('woolg_sward_heightmap.png', 3.2, True), bu.inputs['Height'])
    df = t.nodes.new('ShaderNodeBsdfDiffuse'); L(hsv.outputs[0], df.inputs[0]); L(bu.outputs[0], df.inputs['Normal'])
    em = t.nodes.new('ShaderNodeEmission'); em.inputs[0].default_value = (*lin(haze), 1); mx = t.nodes.new('ShaderNodeMixShader'); mx.inputs[0].default_value = amount
    L(df.outputs[0], mx.inputs[1]); L(em.outputs[0], mx.inputs[2]); L(mx.outputs[0], out.inputs[0]); return m
def hill(name, d, depth, xs, ys, haze, amount, gain, seed):
    U, V = np.meshgrid(np.linspace(-1, 1, 500), np.linspace(0, 1.5, 260)); hx = 1100 / F * d
    X = U * hx; px = X / d * F
    top = np.interp(px, xs, ys) + (fbm(px / 130 + 9, px * 0 + 3, seed) - .5) * 26
    kern = np.hanning(61); kern /= kern.sum(); top = np.apply_along_axis(lambda r: np.convolve(np.pad(r, 30, 'edge'), kern, 'valid'), 1, top)
    prof = 1 - np.abs(1 - V) ** 1.7; Z = 2.76 + (top * prof + (-120) * (1 - prof)) / F * d
    n1 = fbm(U * 7 + 2 * V, V * 3, seed + 20); Z = Z + (n1 - .5) * d * (.021 if d > 100 else .010) * np.clip(1 - np.abs(V - .45) / .55, 0, 1) ** .7
    Y = d - depth * (1 - V)
    R, C = X.shape; v = np.stack([X, Y, Z], -1).reshape(-1, 3); idx = np.arange(R * C).reshape(R, C); f = np.stack([idx[:-1, :-1], idx[:-1, 1:], idx[1:, 1:], idx[1:, :-1]], -1).reshape(-1, 4)
    me = bpy.data.meshes.new(name); me.from_pydata(v.tolist(), [], f.tolist()); me.polygons.foreach_set('use_smooth', [True] * len(me.polygons)); me.materials.append(grass(name, d, haze, amount, gain)); ob = bpy.data.objects.new(name, me); sc.collection.objects.link(ob); return ob
far = hill('far', 230, 70, [-1100, -420, -290, -150, 0, 150, 280, 370, 470, 590, 760, 1100], [250, 330, 372, 448, 482, 504, 492, 478, 484, 504, 470, 380], (108, 106, 122), .62, 2.4, 3)
val = hill('val', 95, 36, [-1100, -590, -400, -200, 0, 300, 590, 1100], [318, 356, 372, 370, 382, 392, 372, 345], (76, 71, 94), .82, 2.6, 14)
for keep, name in ((far, 'hillFar'), (val, 'hillVal')):
    for ob in (far, val): ob.hide_render = ob is not keep
    sc.render.filepath = f'{OUT}/{name}.png'; bpy.ops.render.render(write_still=True)
# sky
h, w = 1024, 512; y = np.linspace(0, 1, h)[:, None] * np.ones((1, w)); x = np.ones((h, 1)) * np.linspace(0, 1, w)[None]
st = np.array([[-.2, 134, 162, 194], [0, 146, 171, 200], [.05, 153, 175, 202], [.13, 155, 178, 205], [.25, 162, 181, 206], [.31, 169, 184, 205], [.345, 174, 184, 203], [.39, 181, 186, 201], [.6, 186, 188, 200]]); yy = y * .75 - .1
sky = np.stack([np.interp(yy, st[:, 0], st[:, k]) for k in (1, 2, 3)], -1)
n = fbm(x * 2.2 + y * 1.5, y * 17, 50); n2 = fbm(x * 3 + 5, y * 9, 60); wis = sm(.50, .78, n) * sm(.25, .6, n2) * np.exp(-((yy - .10) / .07) ** 2) * .8 + sm(.45, .75, n) * sm(.3, .7, n2) * np.exp(-((yy - .285) / .05) ** 2)
sky = sky * (1 - .45 * wis[..., None]) + np.array([206, 208, 216]) * .45 * wis[..., None]; sky += rng.normal(0, .7, sky.shape)
im = bpy.data.images.new('sky', w, h, alpha=False); im.pixels.foreach_set(np.concatenate([sky / 255, np.ones((h, w, 1))], -1)[::-1].astype('f').ravel()); im.filepath_raw = f'{OUT}/sky.png'; im.file_format = 'PNG'; im.save()
