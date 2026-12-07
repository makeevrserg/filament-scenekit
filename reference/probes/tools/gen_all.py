import sys, os, glob
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mk
P = mk.PROBES
for old in glob.glob(os.path.join(P, 'in', '*.json')):
    os.remove(old)
lines = []
def add(name, m, spec='times=0'):
    p = mk.write(name, m)
    lines.append(f"{p}|{P}/out/{name}.json|{spec}")

Q = mk.quat_euler_deg
G = lambda c, s: {"mode": "grid", "count": c, "size": s}
R = lambda **k: dict({"mode": "radial", "count": 4, "radius": 2, "plane": "xy", "start": 0, "end": 360, "align": True}, **k)
LINE = G([201, 1, 1], [20, 0, 0])
# A. grid
for c, s in [([3,1,2],[2,0,1]), ([3,2,2],[2,2,2]), ([1,1,1],[2,2,2]), ([4,1,1],[3,0,0]), ([1,1,4],[0,0,3]), ([2,3,4],[4,6,8]), ([2,2,2],[0,0,0])]:
    add('A_grid_%s_%s' % ('x'.join(map(str,c)), '_'.join(map(str,s))), mk.scene(G(c, s)))
add('A_grid_node_T', mk.scene(G([3,1,2],[2,0,1]), cloner_t=(1,2,3), cloner_r=Q(0,90,0), cloner_s=(2,2,2)))
for plane in ['xy', 'xz', 'zy']:
    for align in [False, True]:
        add('A_radial_%s_a%d' % (plane, align), mk.scene({"mode":"radial","count":8,"radius":2,"plane":plane,"start":0,"end":360,"align":align}))
for st, en in [(0,330),(32,330),(90,180),(0,360)]:
    add('A_radial_se_%d_%d' % (st,en), mk.scene({"mode":"radial","count":6,"radius":1,"plane":"xz","start":st,"end":en,"align":False}))
add('A_radial_se_32_360', mk.scene({"mode":"radial","count":6,"radius":1,"plane":"xz","start":32,"end":360,"align":True}))
add('A_radial_se_0_720', mk.scene({"mode":"radial","count":6,"radius":1,"plane":"xz","start":0,"end":720,"align":False}))
add('A_radial_count1', mk.scene({"mode":"radial","count":1,"radius":1,"plane":"xz","start":0,"end":360,"align":False}))
add('A_radial_align_node', mk.scene({"mode":"radial","count":4,"radius":1,"plane":"xy","start":0,"end":360,"align":True}, cloner_r=Q(0,0,45), cloner_s=(1,2,1)))
# source select
for sel in ['iterate','random']:
    for seed in [0,1,2]:
        add('A_select_%s_seed%d' % (sel, seed), mk.scene(G([40,1,1],[39,0,0]), n_sources=3, select=sel, seed=seed))
add('A_select_random_3x', mk.scene(G([3000,1,1],[3000,0,0]), n_sources=3, select='random', seed=5))
add('A_select_dup_sources', mk.scene(G([7,1,1],[6,0,0]), n_sources=2, source_order=[0, 1, 0]))
add('A_select_shared_datablock', mk.scene(G([7,1,1],[6,0,0]), n_sources=3, src_db=[0, 1, 0]))
add('A_select_random_dup', mk.scene(G([3000,1,1],[3000,0,0]), n_sources=2, source_order=[0, 1, 0], select='random', seed=5))
# source node transforms
add('A_source_t', mk.scene(G([3,1,1],[2,0,0]), src_xf=[((0,1,0), (0,0,0,1), (1,1,1))]))
add('A_source_trs', mk.scene(G([3,1,1],[2,0,0]), src_xf=[((0,1,2), Q(90,0,0), (0.8,0.8,1))]))
add('A_source_trs_radial', mk.scene(R(), src_xf=[((0,0,1), Q(90,0,0), (0.8,0.8,1))]))
add('A_source_two_xf', mk.scene(G([4,1,1],[3,0,0]), n_sources=2, src_xf=[((0,1,0), (0,0,0,1), (1,1,1)), ((0,0,0), Q(0,0,45), (2,2,2))]))
# growth inert
add('A_growth_premise', mk.scene(G([3,1,2],[2,0,1]), gen_extra={"growth": 99, "premise": "FF[+F]", "values": {"angle": 90, "move": 5, "scale": 5, "tropism": 1, "randomness": 1, "seed": 5, "moveMultiplier": 2, "angleMultiplier": 2, "scaleMultiplier": 2, "growAngle": True, "growScale": True, "growMove": True}}))
# N. node hierarchy
def hierarchy():
    m = mk.scene(G([2,1,1],[1,0,0]))
    a = mk.node('group', 'ga', t=(1,2,3), r=Q(0,30,0), s=(2,2,2), children=[len(m['nodes']) + 1])
    b = mk.node('group', 'gb', t=(0,1,0), r=Q(45,0,0), s=(1,2,1), children=[len(m['nodes']) + 2])
    c = mk.node('mesh', 'mc', t=(1,0,0), r=Q(0,0,20), s=(1,1,3), datablock=m['datablocks'][0]['uid'], visible=False)
    m['nodes'] += [a, b, c]
    return m
add('N_hierarchy', hierarchy())
m = mk.scene(G([2,1,1],[1,0,0]))
for n in m['nodes']:
    n['children'] = [c + 1 for c in n['children']]
m['nodes'].insert(0, mk.node('group', 'gp', t=(0,1,0), r=Q(0,0,90), s=(2,2,2), children=[1]))
add('N_cloner_under_group', m)
# B. plain effector
def plain(**kw):
    p = {"type": "plain", "strength": 1, "position": [0,0,0], "rotation": [0,0,0], "scale": 0}
    p.update(kw); return p
BASE = G([3,1,2],[2,0,1])
def pe(name, params, dist=BASE, **kw):
    e = mk.effector('e1', params, **kw.pop('eff', {}))
    add(name, mk.scene(dist, effs=[e], **kw))
for s in [0, 0.5, 1, 2, -1]:
    pe('B_plain_pos_s%s' % s, plain(strength=s, position=[1,2,3]))
for sc in [0.5, -1, 1, 2]:
    pe('B_plain_scale_%s' % sc, plain(scale=sc))
pe('B_plain_scale_-3', plain(scale=-3))
pe('B_plain_scale_s0.5', plain(scale=2, strength=0.5))
pe('B_plain_rot_x30', plain(rotation=[30,0,0]))
pe('B_plain_rot_y90', plain(rotation=[0,90,0]))
pe('B_plain_rot_xyz', plain(rotation=[10,20,30]))
pe('B_plain_rot_s0.5', plain(rotation=[0,90,0], strength=0.5))
pe('B_plain_rot_400', plain(rotation=[400,0,0], strength=0.5))
pe('B_plain_all', plain(position=[1,0,0], rotation=[0,0,90], scale=1))
pe('B_plain_radial_pos', plain(position=[1,0.5,0]), R())
pe('B_plain_radial_rot', plain(rotation=[90,0,0]), R())
pe('B_plain_radial_all', plain(position=[1,0,0], rotation=[0,90,0], scale=1), R())
pe('B_plain_source_xf_pos', plain(position=[1,0,0], rotation=[90,0,0]), src_xf=[((0,1,0), Q(0,0,90), (2,1,1))])
e_node = mk.effector('e1', plain(position=[1,0,0]), t=(5,0,0), r=Q(0,0,90), s=(2,2,2))
add('B_plain_effnode_xf', mk.scene(BASE, effs=[e_node]))
add('B_plain_clonernode_xf', mk.scene(BASE, effs=[mk.effector('e1', plain(position=[1,0,0]))], cloner_t=(1,2,3), cloner_r=Q(0,0,90), cloner_s=(2,2,2)))
# order of effectors
a = lambda: mk.effector('ea', plain(rotation=[0,0,90]))
b = lambda: mk.effector('eb', plain(position=[1,0,0]))
add('B_order_ab', mk.scene(BASE, effs=[a(), b()]))
add('B_order_ba', mk.scene(BASE, effs=[b(), a()]))
c = lambda: mk.effector('ec', plain(scale=1))
add('B_order_ac', mk.scene(BASE, effs=[a(), c()]))
add('B_order_ca', mk.scene(BASE, effs=[c(), a()]))
rx = lambda: mk.effector('erx', plain(rotation=[90,0,0]))
ry = lambda: mk.effector('ery', plain(rotation=[0,90,0]))
add('B_order_rxry', mk.scene(BASE, effs=[rx(), ry()]))
add('B_order_ryrx', mk.scene(BASE, effs=[ry(), rx()]))
add('B_order_ss', mk.scene(BASE, effs=[mk.effector('es1', plain(scale=1)), mk.effector('es2', plain(scale=1))]))
add('B_order_ss_neg', mk.scene(BASE, effs=[mk.effector('es1', plain(scale=-0.5)), mk.effector('es2', plain(scale=1))]))
add('B_order_rot_pos', mk.scene(BASE, effs=[mk.effector('ea', plain(rotation=[0,0,90])), mk.effector('eb', plain(position=[1,0,0], rotation=[90,0,0]))]))
m = mk.scene(BASE, effs=[mk.effector('e1', plain(position=[1,0,0]))]); m['generators'][0]['cloner']['effectors'][0]['enabled'] = False
add('B_effector_ref_disabled', m)
# C. fields on a line, plain effector position (1,0,0) strength 1: weight = x displacement
def fld_probe(name, shape, remap=None, clip=False, clamp=False, ft=(0,0,0), fr=(0,0,0,1), fs=(1,1,1), times='times=0', eff_params=None, dist=LINE, ref=None, **kw):
    f = mk.field('f1', shape, remap, clip, t=ft, r=fr, s=fs)
    e = mk.effector('e1', eff_params or plain(position=[1,0,0]), fields=[f[1]['uid']], clamp=clamp)
    if ref: e[0]['fields'][0].update(ref)
    add(name, mk.scene(dist, effs=[e], flds=[f], **kw), times)
sph = lambda r: {"type": "sphere", "radius": r}
for r in [1, 2.2, 6]:
    fld_probe('C_sphere_r%s' % r, sph(r))
fld_probe('C_sphere_r3_clampFields', sph(3), clamp=True)
fld_probe('C_sphere_inv', sph(3), {"invert": True})
fld_probe('C_sphere_inner0.3', sph(3), {"innerOffset": 0.3})
fld_probe('C_sphere_inner0.7', sph(3), {"innerOffset": 0.7})
fld_probe('C_sphere_inner0.3_inv', sph(3), {"innerOffset": 0.3, "invert": True})
fld_probe('C_sphere_strength0.5', sph(3), {"strength": 0.5})
fld_probe('C_sphere_mult2.3', sph(3), {"multiplier": 2.3})
fld_probe('C_sphere_mult2.3_clamp', sph(3), {"multiplier": 2.3}, clamp=True)
fld_probe('C_sphere_min0_max0.85', sph(3), {"min": 0, "max": 0.85})
fld_probe('C_sphere_min0.2_max0.6', sph(3), {"min": 0.2, "max": 0.6})
fld_probe('C_sphere_min-2_max1', sph(3), {"min": -2, "max": 1})
fld_probe('C_sphere_min-2_max1_clampMin', sph(3), {"min": -2, "max": 1, "clampMin": True})
fld_probe('C_sphere_min-2_max1_clampFields', sph(3), {"min": -2, "max": 1}, clamp=True)
fld_probe('C_sphere_min0_max5', sph(3), {"min": 0, "max": 5})
fld_probe('C_sphere_min0_max5_clampMax', sph(3), {"min": 0, "max": 5, "clampMax": True})
fld_probe('C_sphere_min-2_max5_clampBoth', sph(3), {"min": -2, "max": 5, "clampMin": True, "clampMax": True})
fld_probe('C_sphere_min-2_max1_inv', sph(3), {"min": -2, "max": 1, "invert": True})
fld_probe('C_sphere_min-2_max1_mult2_s0.5', sph(3), {"min": -2, "max": 1, "multiplier": 2, "strength": 0.5})
fld_probe('C_sphere_remap_disabled', sph(3), {"enabled": False, "min": -2, "max": 1, "invert": True, "multiplier": 2})
fld_probe('C_sphere_clipToShape', sph(3), {"min": -2, "max": 1}, clip=True, ft=(2,0,0))
fld_probe('C_sphere_node_offset', sph(3), ft=(2,0,0))
fld_probe('C_sphere_node_scale2', sph(3), fs=(2,2,2))
fld_probe('C_sphere_node_rot', sph(3), fr=Q(0,0,90), fs=(2,1,1))
fld_probe('C_sphere_clonernode', sph(3), cloner_t=(3,0,0), cloner_s=(2,2,2))
fld_probe('C_sphere_w_scale', sph(6), eff_params=plain(scale=1))
fld_probe('C_sphere_w_rot', sph(6), eff_params=plain(rotation=[0,0,90]))
fld_probe('C_sphere_w_rot_pos', sph(6), eff_params=plain(position=[1,0,0], rotation=[0,0,90], strength=0.5))
curve = {"mode": "curve", "curve": {"points": [
    {"x": 0.0125, "y": 1.2072, "interpolation": "bezier", "tangentOut": [0.3333333333333333, 0]},
    {"x": 0.5399, "y": 0.3789, "interpolation": "bezier", "tangentIn": [-0.0012, -0.2502], "tangentOut": [0.0554, 0.8112]},
    {"x": 0.9875, "y": -0.9116, "interpolation": "bezier", "tangentIn": [-0.1666666666, 0]}]}}
curve5 = {"mode": "curve", "curve": {"points": [
    {"x": 0, "y": 0, "interpolation": "bezier", "tangentOut": [0.1, 0]},
    {"x": 0.25, "y": 0.8, "interpolation": "linear"},
    {"x": 0.5, "y": 0.2, "interpolation": "bezier", "tangentIn": [-0.1, 0], "tangentOut": [0.1, 0]},
    {"x": 0.75, "y": 1, "interpolation": "bezier", "tangentIn": [-0.05, 0.3], "tangentOut": [0.05, -0.3]},
    {"x": 1, "y": 0.5, "interpolation": "bezier", "tangentIn": [-0.1, 0]}]}}
fld_probe('C_sphere_contour', sph(3), {"contour": curve})
fld_probe('C_sphere_contour_inv', sph(3), {"contour": curve, "invert": True})
fld_probe('C_sphere_contour_min-2_max1', sph(3), {"contour": curve, "min": -2, "max": 1})
fld_probe('C_sphere_contour_mult2', sph(3), {"contour": curve, "multiplier": 2})
fld_probe('C_sphere_contour5', sph(3), {"contour": curve5})
lin = {"type": "linear", "axis": "x", "length": 1}
for L in [1, 4]:
    fld_probe('C_linear_len%s' % L, dict(lin, length=L))
fld_probe('C_linear_axis_y', dict(lin, axis="y", length=4))
fld_probe('C_linear_axis_y_rot', dict(lin, axis="y", length=4), fr=Q(0,0,-90))
fld_probe('C_linear_axis_z_rot', dict(lin, axis="z", length=4), fr=Q(0,90,0))
fld_probe('C_linear_node_offset', dict(lin, length=4), ft=(3,0,0))
fld_probe('C_linear_node_scale', dict(lin, length=4), fs=(2,2,2))
fld_probe('C_linear_inv', dict(lin, length=4), {"invert": True})
fld_probe('C_linear_clipToShape', dict(lin, length=4), {"min": -2, "max": 1}, clip=True)
rnd = {"type": "random", "randomMode": "random", "seed": 123456, "space": "field", "scale": 1, "relativeScale": [100,100,100], "animationSpeed": 0, "loopPeriod": 0, "drive": "auto", "phase": 0, "randomizedSamplePositions": False, "samplePositionSeed": 123456, "colorShift": 10, "colorAlpha": "none"}
fld_probe('C_random_random_seed123456', rnd)
fld_probe('C_random_random_seed1', dict(rnd, seed=1))
fld_probe('C_random_random_scale0.01', dict(rnd, scale=0.01))
fld_probe('C_random_random_anim', dict(rnd, animationSpeed=1), times='times=0,0.5,1')
fld_probe('C_random_random_clonernode', rnd, cloner_t=(0.37,0,0))
nz = {"type": "perlin", "octaves": 1, "omega": 1, "lacunarity": 2, "distortion": 1.5, "sharpness": 8, "frequency": 1, "variance": 1, "offset": 1, "gain": 2, "density": 0.7, "radius": 0.7, "softness": 0.5}
noisef = dict(rnd, randomMode="noise", noise=nz, scale=1)
PLANE = G([41,1,41],[10.3,0,10.7])
NOFF = (0.13, 0.37, 0.71)
def nfp(name, shape, remap=None, **kw):
    fld_probe(name, shape, remap, dist=kw.pop('dist', PLANE), ft=kw.pop('ft', NOFF), **kw)
nfp('C_noise_base', noisef)
for k, v in [("octaves", 3), ("octaves", 5), ("omega", 0.5), ("lacunarity", 5.6), ("frequency", 2), ("variance", 2), ("gain", 1), ("offset", 0)]:
    nfp('C_noise_%s%s' % (k, v), dict(noisef, noise=dict(nz, **{k: v})))
nfp('C_noise_oct5_lac5.6', dict(noisef, noise=dict(nz, octaves=5, lacunarity=5.6)))
for sc in [0.01, 0.1, 0.5, 2, 100]:
    nfp('C_noise_scale%s' % sc, dict(noisef, scale=sc))
nfp('C_noise_relscale_200_100_100', dict(noisef, relativeScale=[200,100,100]))
nfp('C_noise_scale0.01_relscale10000', dict(noisef, scale=0.01, relativeScale=[10000,10000,10000]))
nfp('C_noise_seed1', dict(noisef, seed=1))
nfp('C_noise_anim', dict(noisef, animationSpeed=1), times='times=0,0.5,1,2')
nfp('C_noise_anim_loop10', dict(noisef, animationSpeed=1, loopPeriod=10), times='times=0,0.5,1,2,10')
nfp('C_noise_node_scale2', noisef, fs=(2,2,2), ft=(0, 0.37, 0))
nfp('C_noise_min-2_max1', noisef, {"min": -2, "max": 1})
nfp('C_noise_busy_rf2', dict(noisef, scale=0.01, noise=dict(nz, octaves=5, lacunarity=5.6)), {"min": -2, "max": 1, "contour": curve}, clip=True)
nfp('C_noise_line', noisef, dist=LINE, ft=(0, 0.37, 0.71))
# multi field combination: sphere r3 then linear length 4
f1 = mk.field('f1', sph(3)); f2 = mk.field('f2', dict(lin, length=4))
for name, blend, opac in [('norm', 'normal', 1), ('add', 'add', 1), ('mult', 'multiply', 1), ('max', 'max', 1), ('min', 'min', 1), ('sub', 'subtract', 1),
                          ('op0.5', 'normal', 0.5), ('add_op0.5', 'add', 0.5), ('mult_op0.5', 'multiply', 0.5)]:
    e = mk.effector('e1', plain(position=[1,0,0]), fields=[f1[1]['uid'], f2[1]['uid']], clamp=False)
    for fl in e[0]['fields']: fl['blend'] = blend
    e[0]['fields'][1]['opacity'] = opac
    add('C_multi_%s' % name, mk.scene(LINE, effs=[e], flds=[f1, f2]), 'times=0')
e = mk.effector('e1', plain(position=[1,0,0]), fields=[f2[1]['uid'], f1[1]['uid']], clamp=False)
e[0]['fields'][0]['blend'] = 'normal'; e[0]['fields'][1]['blend'] = 'multiply'
add('C_multi_mult_reversed', mk.scene(LINE, effs=[e], flds=[f1, f2]), 'times=0')
fld_probe('C_field_opacity0.5', sph(3), ref={"opacity": 0.5})
fld_probe('C_field_add_single', sph(3), ref={"blend": "add"})
fld_probe('C_field_mult_single', sph(3), ref={"blend": "multiply"})
fld_probe('C_field_disabled', sph(3), ref={"enabled": False})
fld_probe('C_field_value_false', sph(3), ref={"value": False})
f = mk.field('f1', sph(3))
add('C_field_after_plain', mk.scene(LINE, effs=[mk.effector('e0', plain(position=[3,0,0])), mk.effector('e1', plain(position=[1,0,0]), fields=[f[1]['uid']], clamp=False)], flds=[f]))
# D. other effectors
L2 = G([41,1,1],[8,0,0]); L3 = G([9,1,9],[8,0,8])
def ee(name, params, grid=L3, times='times=0', fields=(), flds=(), **kw):
    e = mk.effector('e1', params, fields=list(fields), clamp=kw.pop('clamp', True))
    add(name, mk.scene(grid, effs=[e], flds=list(flds), **kw), times)
at = lambda **k: dict({"type": "attract", "strength": 1, "point": [0,0,0], "target": None, "spread": 0}, **k)
for s in [0.5, 1, 2, -1, -5]:
    ee('D_attract_s%s' % s, at(strength=s), L2)
ee('D_attract_point', at(point=[1,2,3]), L3)
ee('D_attract_point_s0.5', at(point=[1,2,3], strength=0.5), L3)
ee('D_attract_spread0.6', at(spread=0.6), L2)
ee('D_attract_s0.5_spread0.6', at(spread=0.6, strength=0.5), L3)
ee('D_attract_s0.5_spread2', at(spread=2, strength=0.5), L3)
ee('D_attract_point_clonerxf', at(point=[1,0,0], strength=0.5), L2, cloner_t=(0,1,0), cloner_s=(2,2,2), cloner_r=Q(0,0,90))
tg = mk.node('group', 'tgt', t=(2,1,0))
add('D_attract_target', mk.scene(L2, effs=[mk.effector('e1', at(target=tg['uid'], strength=1))], extra_nodes=[tg]))
add('D_attract_target_point', mk.scene(L2, effs=[mk.effector('e1', at(target=tg['uid'], point=[1,0,0]))], extra_nodes=[tg]))
add('D_attract_target_s0.5_clonerxf', mk.scene(L2, effs=[mk.effector('e1', at(target=tg['uid'], strength=0.5))], extra_nodes=[tg], cloner_t=(0,1,0), cloner_s=(2,2,2), cloner_r=Q(0,0,90)))
fs3 = mk.field('f1', sph(3))
ee('D_attract_field', at(strength=1), L2, fields=[fs3[1]['uid']], flds=[fs3], clamp=False)
pa = lambda **k: dict({"type": "pushApart", "mode": "fromTarget", "strength": 1, "distance": 0.5, "point": [0,0,0]}, **k)
for s in [0.5, 1, -4]:
    ee('D_push_s%s' % s, pa(strength=s), L2)
for d in [0.25, 1, 2]:
    ee('D_push_dist%s' % d, pa(distance=d), L2)
ee('D_push_point', pa(point=[1,0,2]), L3)
ee('D_push_grid_dense', pa(distance=1), G([6,1,6],[2.5,0,2.5]))
ee('D_push_mode_fromTarget', pa(mode='fromTarget'), L3)
ee('D_push_clonerxf', pa(point=[1,0,0]), L2, cloner_t=(0,1,0), cloner_s=(2,2,2), cloner_r=Q(0,0,90))
ee('D_push_target', dict(pa(), target=tg['uid']), L3, extra_nodes=[tg])
ee('D_push_field', pa(strength=1, distance=1), L2, fields=[fs3[1]['uid']], flds=[fs3], clamp=False)
# E. random effector (noise)
rd = lambda **k: dict({"type": "random", "strength": 1, "position": [0,0,0], "rotation": [0,0,0], "scale": 0, "noise": {"scale": 1, "evolution": 0, "octaves": 1, "loopCells": 1}}, **k)
ee('E_rand_pos', rd(position=[1,0,0]), LINE)
ee('E_rand_pos_s2', rd(position=[1,0,0], strength=2), LINE)
ee('E_rand_pos_amp3', rd(position=[3,0,0]), LINE)
ee('E_rand_pos_xyz', rd(position=[1,2,3]), G([60,1,1],[6,0,0]))
ee('E_rand_scale', rd(scale=1), LINE)
ee('E_rand_rot', rd(rotation=[90,0,0]), LINE)
ee('E_rand_rot_xyz', rd(rotation=[90,90,90]), G([30,1,30],[29.3,0,28.7]))
for sc in [0.1, 0.5, 2, 5]:
    ee('E_rand_nscale%s' % sc, rd(position=[1,0,0], noise={"scale": sc, "evolution": 0, "octaves": 1, "loopCells": 1}), LINE)
for o in [2, 3]:
    ee('E_rand_oct%d' % o, rd(position=[1,0,0], noise={"scale": 1, "evolution": 0, "octaves": o, "loopCells": 1}), LINE)
for lc in [1, 2]:
    ee('E_rand_loopCells%d' % lc, rd(position=[1,0,0], noise={"scale": 1, "evolution": 0, "octaves": 1, "loopCells": lc}), LINE)
for lc in [1, 2, 3]:
    ee('E_rand_loopCells%d_evo0.3' % lc, rd(position=[1,0,0], noise={"scale": 1, "evolution": 0.3, "octaves": 1, "loopCells": lc}), G([30,1,30],[29.3,0,28.7]))
for ev in [0.09, 0.5, 1.0]:
    ee('E_rand_evo%s' % ev, rd(position=[1,0,0], noise={"scale": 1, "evolution": ev, "octaves": 1, "loopCells": 1}), LINE)
ee('E_rand_3d_plane', rd(position=[1,0,0]), G([30,1,30],[29,0,29]))
ee('E_rand_3d_plane_off', rd(position=[1,1,1]), G([30,1,30],[29.3,0,28.7]))
ee('E_rand_clonernode', rd(position=[1,0,0]), L2, cloner_t=(0.37,0,0), cloner_s=(2,2,2))
ee('E_rand_time', rd(position=[1,0,0]), G([30,1,30],[29.3,0,28.7]), 'times=0,1,2')
ee('E_rand_field', rd(position=[1,0,0]), LINE, fields=[fs3[1]['uid']], flds=[fs3], clamp=False)
add('E_rand_after_plain', mk.scene(LINE, effs=[mk.effector('e0', plain(position=[0.37,0,0])), mk.effector('e1', rd(position=[1,0,0]))]))
# F. curl
cu = lambda **k: dict({"type": "curl", "mode": "stream", "scale": 1.3, "seed": 7, "octaves": 2, "roughness": 0, "travel": 5, "loopPeriod": 5, "timeScale": -0.1, "drive": "auto", "phase": 0, "lapsMin": 1, "lapsMax": 3, "follow": 1, "align": 1, "alignAxis": "+y", "life": 0.7, "birthSpread": 1, "fadeIn": 0.12, "fadeOut": 0.26, "phaseSpread": 1}, **k)
T = 'times=0,0.25,0.5,1,2,3,5,6,7.5,10'
ee('F_curl_base', cu(), L3, T)
ee('F_curl_travel0', cu(travel=0), L3, T)
ee('F_curl_travel2', cu(travel=2), L3, T)
ee('F_curl_life1', cu(life=1), L3, T)
ee('F_curl_life0.3', cu(life=0.3), L3, T)
ee('F_curl_laps1_1', cu(lapsMin=1, lapsMax=1), L3, T)
ee('F_curl_timescale0', cu(timeScale=0), L3, T)
ee('F_curl_timescale1', cu(timeScale=1), L3, T)
ee('F_curl_loop10', cu(loopPeriod=10), L3, T)
ee('F_curl_phase0.5', cu(phase=0.5), L3, T)
ee('F_curl_scale3', cu(scale=3), L3, T)
ee('F_curl_noalign', cu(align=0), L3, T)
ee('F_curl_follow0', cu(follow=0), L3, T)
ee('F_curl_spread0', cu(birthSpread=0, phaseSpread=0), L3, T)
ee('F_curl_fade0', cu(fadeIn=0, fadeOut=0), L3, T)
ee('F_curl_seed1', cu(seed=1), L3, T)
ee('F_curl_roughness0.4', cu(roughness=0.4), L3, T)
ee('F_curl_drive_manual', cu(drive='manual'), L3, T)
ee('F_curl_mode_loop', cu(mode='loop'), L3, T)
ee('F_curl_follow0.5', cu(follow=0.5), L3, T)
ee('F_curl_align_x', cu(alignAxis='+x'), L3, T)
ee('F_curl_field', cu(), L3, T, fields=[fs3[1]['uid']], flds=[fs3], clamp=False)
TD = 'times=' + ','.join('%g' % (0.25 * i) for i in range(81))
ee('F_curl_spread0_dense', cu(birthSpread=0, phaseSpread=0, timeScale=-1), L3, TD)
ee('F_curl_spread0_laps1_dense', cu(birthSpread=0, phaseSpread=0, timeScale=-1, lapsMin=1, lapsMax=1), L3, TD)
ee('F_curl_phasespread0_dense', cu(phaseSpread=0, timeScale=-1, lapsMin=1, lapsMax=1), L3, TD)
ee('F_curl_birthspread0_dense', cu(birthSpread=0, timeScale=-1, lapsMin=1, lapsMax=1), L3, TD)
ee('F_curl_intro', cu(fadeIn=0, fadeOut=0), L3, 'times=' + ','.join('%g' % (0.05 * i) for i in range(13)))
# round 3: group sources, source outside the cloner, big statistics probes, scene curl at t=0
def group_source():
    m = mk.scene(R())
    db = m['datablocks'][0]['uid']
    src = m['nodes'][1]
    child = mk.node('mesh', 'gchild', t=(2,0,0), r=Q(0,0,90), s=(0.8,0.8,0.8), datablock=db)
    src.update({'kind': 'group', 't': None})
    src.pop('datablock'); src.pop('t')
    src['translation'] = [0, 1, 0]; src['rotation'] = Q(30,0,0); src['scale'] = [1.25, 1.25, 1.25]
    src['children'] = [len(m['nodes'])]
    m['nodes'].append(child)
    return m
add('A_source_group', group_source())
def outside_source():
    m = mk.scene(G([3,1,1],[2,0,0]))
    nodes = m['nodes']
    src = nodes[1]
    src['translation'] = [0, 1, 0]; src['rotation'] = Q(0,0,20); src['scale'] = [1, 2, 1]
    nodes[0]['children'] = []
    gs = mk.node('group', 'gsrc', t=(5,0,0), r=Q(0,45,0), s=(2,2,2), children=[1])
    gc = mk.node('group', 'gcl', t=(0,3,0), r=Q(0,0,30), s=(0.5,0.5,0.5), children=[0])
    nodes += [gs, gc]
    return m
add('A_source_outside', outside_source())
BIG = G([30,1,30],[29,0,29])
for name, kw in [('base', {}), ('travel2', {'travel': 2}), ('scale3', {'scale': 3}), ('life0.3', {'life': 0.3}), ('life1', {'life': 1}),
                 ('laps1_1', {'lapsMin': 1, 'lapsMax': 1}), ('timescale1', {'timeScale': 1}), ('loop10', {'loopPeriod': 10}),
                 ('mode_loop', {'mode': 'loop'}), ('seed1', {'seed': 1}), ('roughness0.4', {'roughness': 0.4}), ('follow0.5', {'follow': 0.5})]:
    ee('F_big_%s' % name, cu(**kw), BIG, T)
fs6 = mk.field('f1', sph(6))
ee('F_big_field', cu(), BIG, T, fields=[fs6[1]['uid']], flds=[fs6], clamp=False)
VOL = G([30,3,30],[29.3,2.37,28.7])
for name, params in [('pos_xyz', rd(position=[1,1,1])), ('rot_xyz', rd(rotation=[90,90,90])), ('scale', rd(scale=1)),
                     ('nscale2', rd(position=[1,1,1], noise={"scale": 2, "evolution": 0, "octaves": 1, "loopCells": 1})),
                     ('nscale0.3', rd(position=[1,1,1], noise={"scale": 0.3, "evolution": 0, "octaves": 1, "loopCells": 1})),
                     ('oct2', rd(position=[1,1,1], noise={"scale": 1, "evolution": 0, "octaves": 2, "loopCells": 1})),
                     ('oct3', rd(position=[1,1,1], noise={"scale": 1, "evolution": 0, "octaves": 3, "loopCells": 1})),
                     ('evo0.3', rd(position=[1,1,1], noise={"scale": 1, "evolution": 0.3, "octaves": 1, "loopCells": 1}))]:
    ee('E_big_%s' % name, params, VOL)
ee('E_big_field', rd(position=[1,1,1]), VOL, fields=[fs6[1]['uid']], flds=[fs6], clamp=False)
import json as _json
ONB = os.path.expanduser('~/Desktop/scenekit/reference/tride-projects/busy_onboarding_1.7')
onb = _json.load(open(ONB + '/proj/manifest.json'))
gen = [g for g in onb['generators'] if g['id'] == 'cloner_4'][0]
eff_by_node = {n['uid']: n.get('effector') for n in onb['nodes']}
types = {e['id']: e['params']['type'] for e in onb['effectors']}
gen['cloner']['effectors'] = [r for r in gen['cloner']['effectors'] if types.get(eff_by_node.get(r['node'])) == 'curl']
p_onb = mk.write('S_onb_curl', onb)
lines.append(f"{p_onb}|{P}/out/S_onb_curl.json|times=0,0.05,0.1,0.3,1;base={ONB}/busy_onboarding_1.7.trd")
# round 4: does the curl life cycle depend on the clone count or on the scene's parameters?
onb_curl = dict(cu(), scale=1, seed=10, roughness=0.2, travel=4, timeScale=-0.02)
ee('F_count_9x9_onbparams', onb_curl, L3, 'times=0,0.5,1')
for name, grid in [('1600', G([40,1,40],[39,0,39])), ('4096', G([64,1,64],[63,0,63])), ('10000', G([100,1,100],[99,0,99])), ('21600', G([30,30,24],[1,1,2]))]:
    ee('F_count_%s' % name, cu(), grid, 'times=0,0.5,1')
open(P + '/batch_all.txt', 'w').write('\n'.join(lines) + '\n')
new = [l for l in lines if not os.path.exists(l.split('|')[1])]
open(P + '/batch_new.txt', 'w').write('\n'.join(new) + '\n')
print(len(lines), 'probes,', len(new), 'without output')
