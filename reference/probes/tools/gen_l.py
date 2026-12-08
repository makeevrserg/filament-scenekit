import copy, json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mk

P = mk.PROBES
IN = os.path.join(P, 'in_l')
ZEN = os.path.expanduser('~/Desktop/scenekit/reference/tride-projects/zen_5.1/proj/manifest.json')
os.makedirs(IN, exist_ok=True)
lines = []
U = mk._u
MODULES = ['S', 'E', 'K', 'O', 'Q', 'B']

VALUES = {"angle": 90, "move": 1, "scale": 0.1, "tropism": 0, "randomness": 0, "seed": 7, "moveMultiplier": 0.5,
          "angleMultiplier": 0.5, "scaleMultiplier": 0.5, "growAngle": False, "growScale": False, "growMove": False}
RENDER = {"mode": "lines", "radial": 4, "capEnds": False, "capStyle": "flat", "start": 0, "end": 1, "offset": 0}
CURVE = {"type": "catmull_rom", "subdivisions": 1, "tension": 0.5}
PULSE_OFF = {"enabled": False, "emit": False, "capacity": 16, "rate": 2, "rateJitter": 0, "speed": 0.5, "speedJitter": 0, "length": 0.01,
             "tail": 0.08, "spread": 0, "color": [0, 0.6, 0.2], "intensity": 4, "seed": 0}


def lsys(premise, rules='', growth=0, values=None, render=None, curve=None, modules=None, pens=None, pulse=None, params=None, extra=None):
    v = dict(VALUES)
    v.update(values or {})
    r = dict(RENDER)
    r.update(render or {})
    c = dict(CURVE)
    c.update(curve or {})
    g = {"id": "ls", "uuid": U('gen_ls'), "name": "ls", "kind": "lsystem", "premise": premise, "rules": rules, "contextIgnore": "",
         "growth": growth, "values": v, "params": params or {}, "curve": c, "render": r,
         "modules": modules if modules is not None else {s: {"datablock": U('db_mod_' + s), "align": "tangent"} for s in MODULES},
         "pens": pens or {}}
    if pulse is not None:
        g['pulse'] = pulse
    if extra:
        g.update(extra)
    return g


def scene(gen, more_generators=(), more_nodes=(), node_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1))):
    m = mk.base()
    m['datablocks'] = [mk.sphere('mod_' + s, 0.5) for s in MODULES] + [mk.sphere('seed_src', 0.05)]
    t, r, s = node_xf
    ls_node = mk.node('lsystem', 'lsnode', t=t, r=r, s=s, generator=gen['id'])
    cam = mk.node('camera', 'CAM', t=(0, 0, 10), camera='camera_1')
    m['nodes'] = [ls_node, cam] + list(more_nodes)
    m['generators'] = [gen] + list(more_generators)
    return m


def add(name, m, times=('0',), level=1, extra=''):
    p = os.path.join(IN, name + '.json')
    json.dump(m, open(p, 'w'))
    lines.append(f"{p}|{P}/out/{name}.json|times={','.join(times)};noinst=0;lsys={level}{extra}")


def probe(name, premise, rules='', growth=0, times=('0',), level=1, node_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1)), **kw):
    add(name, scene(lsys(premise, rules, growth, **kw), node_xf=node_xf), times, level)


# --- T: turtle commands (static premise, no rules) ---
probe('L_T_S', 'S')
probe('L_T_FS', 'FS')
probe('L_T_F2S', 'F(2)S')
probe('L_T_FFS', 'FFS')
probe('L_T_fS', 'fS')
probe('L_T_move2', 'FS', values={"move": 2})
probe('L_T_angle45', '+FS', values={"angle": 45})
for c, nm in [('+', 'plus'), ('-', 'minus'), ('&', 'amp'), ('^', 'caret'), ('/', 'slash'), ('\\', 'bslash'), ('|', 'pipe'), ('*', 'star'),
              ('$', 'dollar'), ('%', 'pct')]:
    probe('L_T_c_%s' % nm, '&(20)/(10)F%sFS' % c)
    probe('L_T_c_%s_30' % nm, '&(20)/(10)F%s(30)FS' % c)
# letter sweep: which characters are commands (S bound; E for the S sweep)
SWEEP = [chr(i) for i in range(33, 127) if chr(i) not in '()[],S']
for ch in SWEEP:
    tag = ch if ch.isalnum() else 'x%02x' % ord(ch)
    if ch.isalpha():
        tag = ('U' if ch.isupper() else 'l') + ch
    mods = {"S": {"datablock": U('db_mod_S'), "align": "tangent"}} if ch not in MODULES else {"Z": {"datablock": U('db_mod_S'), "align": "tangent"}}
    target = 'S' if ch not in MODULES else 'Z'
    probe('L_W_%s' % tag, '&(20)/(10)F%sF%s' % (ch, target), modules=mods)
    probe('L_W_%s_a' % tag, '&(20)/(10)F%s(0.5)F%s' % (ch, target), modules=mods)
    probe('L_W_%s_b' % tag, '&(20)/(10)F%s(0.5,0.25,2)F%s' % (ch, target), modules=mods)
probe('L_W_base', '&(20)/(10)FFS', modules={"S": {"datablock": U('db_mod_S'), "align": "tangent"}})
# branches, widths, module sizes, align
probe('L_T_branch', '[+FS]FE')
probe('L_T_branch_nested', 'F[+F[-FS]E]FK')
probe('L_T_width', '!(0.5)S')
probe('L_T_width2', '!(0.5)!(0.5)FS')
probe('L_T_width_default', '!S')
probe('L_T_mod1', 'S(2)')
probe('L_T_mod3', 'S(1,2,3)')
probe('L_T_mod_width', '!(0.5)S(2)')
probe('L_T_mod_scale', 'S', values={"scale": 0.3})
probe('L_T_align_world', '&(30)/(20)FS', modules={"S": {"datablock": U('db_mod_S'), "align": "world"}})
probe('L_T_mult_step', '"FS')
probe('L_T_mult_step2', '"(2)FS')
probe('L_T_mult_angle', ';+FS')
probe('L_T_mult_angle2', ';(2)+FS')
probe('L_T_offset', 'M(1,2,3)S')
probe('L_T_offset_rot', '&(90)M(1,2,3)S')
probe('L_T_offset_nodraw', 'm(1,2,3)S')
probe('L_T_tropism', '&(90)FFFS', values={"tropism": 0.5})
probe('L_T_tropism_T', '&(90)T(0.5)FS')
probe('L_T_tropism_Tdef', '&(90)TFS', values={"tropism": 0.5})
probe('L_T_tropism_Tneg', '&(90)T(-3)FS')
probe('L_T_tropism_vals', '&(60)FS', values={"tropism": 0.1})
probe('L_T_dollar', '&(45)/(30)$S')
probe('L_T_cut', '[F%FS]FE')
probe('L_T_unbalanced', 'F]FS')
probe('L_T_zen_spiral', '/(25)&(5)M(1.578,0.8,-0.161)&(41.75)\\(-175.5)FS')
probe('L_T_node_xf', 'F+FS', node_xf=((1, 2, 3), mk.quat_euler_deg(0, 30, 0), (2, 2, 2)))

# --- G: growth / derivation ---
for g in [0, 0.5, 1, 1.5, 2, 2.5, 3]:
    probe('L_G_count_%g' % g, 'A', 'A=FSA', growth=g)
for g in [1.5, 2.5, 2.25, 2.75]:
    probe('L_G_move_%g' % g, 'A', 'A=FSA', growth=g, values={"growMove": True})
    probe('L_G_angle_%g' % g, 'A', 'A=+FSA', growth=g, values={"growAngle": True})
    probe('L_G_scale_%g' % g, 'A', 'A=!(0.8)FSA', growth=g, values={"growScale": True})
probe('L_G_premise_F_2.5', 'FSA', 'A=FEA', growth=2.5, values={"growMove": True})
probe('L_G_premise_F_2.5_off', 'FSA', 'A=FEA', growth=2.5)
probe('L_G_multipliers', 'A', 'A="F;+!SA', growth=3)
probe('L_G_branchy', 'A', 'A=F[+A][-A]S', growth=3)
probe('L_G_frules', 'F', 'F=F+F', growth=2)
probe('L_G_frules_S', 'FS', 'F=FF', growth=2)
probe('L_G_frules_2.5', 'FS', 'F=FF', growth=2.5, values={"growMove": True})
# variable readouts: module size args
VAR_SETS = [('v1', ['_born', '_age', '_growth', '_level', '_index', '_total']),
            ('v2', ['_length', '_move', '_scale', '_rotate', '_rnd', '_x']),
            ('v3', ['_y', '_z', 'params.p', 'random', '_born+_age', '_age*0'])]
for tag, vs in VAR_SETS:
    succ = ''.join('%s(10+%s)' % (MODULES[i], v) for i, v in enumerate(vs))
    for g in [1, 2.5, 3]:
        probe('L_V_%s_%g' % (tag, g), 'A', 'A=F%sA' % succ, growth=g, params={"p": 0.25})
    probe('L_V_%s_prem' % tag, 'F' + succ, growth=0, params={"p": 0.25})
probe('L_V_pos', 'A', 'A=+FS(10+_x)E(10+_y)K(10+_z)A', growth=3)
probe('L_V_turtle_time', 'A', 'A=F(_age)SA', growth=2.5)
probe('L_V_turtle_time_b', 'A', 'A=F(_age)SA', growth=2.75)
probe('L_V_cond_growth_1.5', 'A', 'A:(_growth>2)=FE\nA=FSA', growth=1.5)
probe('L_V_cond_growth_2.5', 'A', 'A:(_growth>2)=FE\nA=FSA', growth=2.5)
probe('L_V_cond_growth_3.5', 'A', 'A:(_growth>2)=FE\nA=FSA', growth=3.5)
probe('L_V_cond_age', 'A', 'A:(_age>1)=FE\nA=FSA', growth=3.5)
probe('L_V_cond_y', 'A', 'A:(_y>1.5)=FE\nA=FSA', growth=4)
probe('L_V_param_cond', 'A(3)', 'A(n):(n>0)=FSA(n-1)\nA(n):(n<=0)=E', growth=5)
probe('L_V_param_pass', 'A(1,2)', 'A(a,b)=F(a)S(b)A(a+1,b*2)', growth=3)
probe('L_V_empty_succ', 'FD(2)S', 'D(n):(n>0)=ED(n-1)\nD(n):(n<=0)=', growth=4)
probe('L_V_rnd_3', 'A', 'A=FS(10+_rnd)E(10+_rnd)A', growth=3)
probe('L_V_rnd_3.5', 'A', 'A=FS(10+_rnd)E(10+_rnd)A', growth=3.5)
probe('L_V_rnd_4', 'A', 'A=FS(10+_rnd)E(10+_rnd)A', growth=4)
probe('L_V_rnd_seed8', 'A', 'A=FS(10+_rnd)E(10+_rnd)A', growth=3, values={"seed": 8})
probe('L_V_rnd_turn', 'A', 'A=F/(100*_rnd)&(30)S(1+_rnd)A', growth=4, times=('0', '1'))
probe('L_V_randomness', 'FFFS', values={"randomness": 0.5})
for seed in [7, 8, 9]:
    probe('L_V_stoch_%d' % seed, 'A', 'A=FSA:0.5\nA=FEA:0.5', growth=12, values={"seed": seed})
probe('L_V_stoch_weights', 'A', 'A=FSA:0.8\nA=FEA:0.2', growth=12)
probe('L_V_stoch_cond', 'A(5)', 'A(n):(n>0)=FSA(n-1):0.5\nA(n):(n>0)=FEA(n-1):0.5\nA(n):(n<=0)=K', growth=8)
probe('L_V_stoch_growth_a', 'A', 'A=FSA:0.5\nA=FEA:0.5', growth=6)
probe('L_V_stoch_growth_b', 'A', 'A=FSA:0.5\nA=FEA:0.5', growth=6.5)
probe('L_V_stoch_growth_c', 'A', 'A=FSA:0.5\nA=FEA:0.5', growth=7)

# --- C: curves and sweep geometry ---
PATH = 'F+(30)F&(40)F/(50)-(20)FS'
for ct, sub, ten in [('catmull_rom', 1, 0.5), ('catmull_rom', 4, 0.5), ('catmull_rom', 4, 1), ('catmull_rom', 4, 0), ('bspline', 1, 0.5),
                     ('bspline', 4, 0.5), ('bspline', 4, 1), ('linear', 4, 0.5)]:
    probe('L_C_%s_%d_%g' % (ct, sub, ten), PATH, curve={"type": ct, "subdivisions": sub, "tension": ten}, level=2)
probe('L_C_branch_lines', 'F[+FS]F[-F[&FE]F]FK', level=2)
probe('L_C_nodraw', 'FfFS', level=2)
probe('L_C_half', 'FfF(0.5)S', level=2)
SW = {"mode": "sweep", "radial": 4, "capEnds": False, "capStyle": "flat", "start": 0, "end": 1, "offset": 0}
probe('L_C_sweep_straight', 'FFS', render=SW, level=2)
probe('L_C_sweep_r8', 'FFS', render=dict(SW, radial=8), level=2)
probe('L_C_sweep_caps', 'FFS', render=dict(SW, capEnds=True), level=2)
probe('L_C_sweep_caps_round', 'FFS', render=dict(SW, capEnds=True, capStyle='round'), level=2)
probe('L_C_sweep_bend', PATH, render=SW, level=2)
probe('L_C_sweep_bend_bs4', PATH, render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L_C_sweep_width', 'F!(0.5)F!(0.5)FS', render=SW, level=2)
probe('L_C_sweep_scale0.3', 'FFS', render=SW, values={"scale": 0.3}, level=2)
TAPER = {"points": [{"x": 0, "y": 1.2, "interpolation": "bezier"}, {"x": 0.6, "y": 0.78, "interpolation": "bezier"},
                    {"x": 0.9, "y": 0.36, "interpolation": "bezier"}, {"x": 1, "y": 0.2, "interpolation": "bezier"}]}
probe('L_C_sweep_taper', 'FFFFS', render=dict(SW, taper=TAPER), level=2)
probe('L_C_sweep_taper_lin', 'FFFFS', render=dict(SW, taper={"points": [{"x": 0, "y": 1, "interpolation": "linear"},
                                                                       {"x": 1, "y": 0, "interpolation": "linear"}]}), level=2)
probe('L_C_sweep_start_end', 'FFFFS', render=dict(SW, start=0.25, end=0.75), level=2)
probe('L_C_sweep_offset', 'FFFFS', render=dict(SW, offset=0.25), level=2)
probe('L_C_sweep_branches', 'F[+FS]F[-F[&FE]F]FK', render=SW, level=2)
probe('L_C_sweep_branch_width', 'F[!(0.5)+FS]FK', render=SW, level=2)
probe('L_C_sweep_none', 'FFS', render=dict(SW, mode='none'), level=2)
probe('L_C_sweep_material', 'FFS', render=dict(SW, material='material_11'), level=2)
probe('L_C_sweep_growth', 'A', 'A=FSA', growth=2.5, render=SW, values={"growMove": True}, level=2)

# --- R: pens ---
RUFFLE = {"amplitude": 0.24, "waves": 3, "phase": 109}
PEN_TAPER = {"points": [{"x": 0, "y": 0.1, "interpolation": "linear"}, {"x": 0.16, "y": 0.97, "interpolation": "linear"},
                        {"x": 1, "y": 0.02, "interpolation": "linear"}]}


def pen(fold=12, columns=5, ruffle=None, width=3.53, taper=None, material='material_0'):
    p = {"section": {"kind": "ribbon", "fold": fold, "columns": columns, "ruffle": ruffle or {"amplitude": 0, "waves": 3, "phase": 0}},
         "width": width}
    if taper is not None:
        p['taper'] = taper
    if material:
        p['material'] = material
    return {"W": p}


PEN_PATH = 'F[$W^(12)FFFF]FS'
probe('L_R_flat', PEN_PATH, pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L_R_c5', PEN_PATH, pens=pen(fold=0, columns=5, width=1), render=SW, level=2)
probe('L_R_fold', PEN_PATH, pens=pen(fold=12, columns=5, width=1), render=SW, level=2)
probe('L_R_fold45', PEN_PATH, pens=pen(fold=45, columns=3, width=1), render=SW, level=2)
probe('L_R_width', PEN_PATH, pens=pen(fold=0, columns=3, width=3.53), render=SW, level=2)
probe('L_R_ruffle', PEN_PATH, pens=pen(fold=0, columns=5, width=1, ruffle=RUFFLE), render=SW, level=2)
probe('L_R_ruffle_w1', PEN_PATH, pens=pen(fold=0, columns=5, width=1, ruffle={"amplitude": 0.5, "waves": 1, "phase": 0}), render=SW, level=2)
probe('L_R_taper', PEN_PATH, pens=pen(fold=0, columns=3, width=1, taper=PEN_TAPER), render=SW, level=2)
probe('L_R_zenlike', 'F[$!(0.85)W^(12)FFFFFFFF]FS', pens=pen(ruffle=RUFFLE, taper=PEN_TAPER), render=SW, level=2)
probe('L_R_bang', 'F[$!(0.5)W^(12)FFFF]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L_R_nested', 'F[W+FF[-FF]FF]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L_R_lines', PEN_PATH, pens=pen(fold=0, columns=3, width=1), level=2)
probe('L_R_curve_bs', PEN_PATH, pens=pen(fold=0, columns=3, width=1), render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L_R_nomat', PEN_PATH, pens=pen(fold=0, columns=3, width=1, material=None), render=SW, level=2)

# --- P: pulse ---
PULSE = {"enabled": True, "emit": True, "capacity": 128, "rate": 2, "rateJitter": 0, "speed": 0.5, "speedJitter": 0, "length": 0.01,
         "tail": 0.08, "spread": 0, "color": [0, 0.6, 0.2], "intensity": 4, "seed": 0}
PT = tuple('%g' % (i * 0.25) for i in range(0, 25))
probe('L_P_basic', 'FFFFS', render=SW, pulse=PULSE, times=PT)
probe('L_P_branch', 'FF[+FFS]FF[-FFE]FFK', render=SW, pulse=PULSE, times=PT)
probe('L_P_jitter', 'FFFFS', render=SW, pulse=dict(PULSE, rateJitter=0.35, speedJitter=0.35), times=PT)
probe('L_P_seed1', 'FFFFS', render=SW, pulse=dict(PULSE, rateJitter=0.35, speedJitter=0.35, seed=1), times=PT)
probe('L_P_spread', 'FF[+FFS]FF[-FFE]FFK', render=SW, pulse=dict(PULSE, spread=0.5), times=PT)
probe('L_P_rate5', 'FFFFS', render=SW, pulse=dict(PULSE, rate=5, speed=1), times=PT)
probe('L_P_noemit', 'FFFFS', render=SW, pulse=dict(PULSE, emit=False), times=PT)
probe('L_P_geo', 'FF[+FFS]FF[-FFE]FFK', render=SW, pulse=PULSE, times=('0',), level=2)
probe('L_P_disabled', 'FFFFS', render=SW, pulse=dict(PULSE, enabled=False), times=('0', '1'))


# --- MC: cloner with modules distribution ---
def mc(name, premise, rules, growth, symbols, count, seed=31, source_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1)), cl_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1)),
       ls_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1)), select='iterate', n_src=1):
    gen = lsys(premise, rules, growth)
    src_nodes = []
    for i in range(n_src):
        t, r, s = source_xf
        src_nodes.append(mk.node('mesh', 'mc_src%d' % i, t=t, r=r, s=s, datablock=U('db_seed_src') if i == 0 else U('db_mod_E')))
    t, r, s = cl_xf
    cl = mk.node('cloner', 'mc_cl', t=t, r=r, s=s, children=[3 + i for i in range(n_src)], generator='mc')
    clg = {"id": "mc", "uuid": U('gen_mc'), "name": "mc", "kind": "cloner", "premise": "F", "rules": "", "contextIgnore": "", "growth": 5,
           "values": dict(VALUES), "curve": dict(CURVE), "render": dict(RENDER),
           "cloner": {"sources": [n['uid'] for n in src_nodes], "select": select,
                      "distribution": {"mode": "modules", "generator": "ls", "symbols": symbols, "count": count, "seed": seed},
                      "effectors": [], "seed": seed}}
    m = scene(gen, more_generators=[clg], more_nodes=[cl] + src_nodes, node_xf=ls_xf)
    add(name, m, level=1)


MC_P = 'A'
MC_R = 'A=F+(30)&(20)S(1.5)E[-FK]A'
mc('L_MC_basic', MC_P, MC_R, 6, ['S'], 4)
mc('L_MC_all', MC_P, MC_R, 6, ['S'], 28)
mc('L_MC_two', MC_P, MC_R, 6, ['S', 'E'], 5)
mc('L_MC_three', MC_P, MC_R, 6, ['S', 'E', 'K'], 28)
mc('L_MC_seed7', MC_P, MC_R, 6, ['S', 'E', 'K'], 5, seed=7)
mc('L_MC_count0', MC_P, MC_R, 6, ['S'], 0)
mc('L_MC_src_xf', MC_P, MC_R, 6, ['S'], 28, source_xf=((0.1, 0.2, 0.3), mk.quat_euler_deg(30, 0, 0), (2, 1, 1)))
mc('L_MC_cl_xf', MC_P, MC_R, 6, ['S'], 28, cl_xf=((1, 0, 0), mk.quat_euler_deg(0, 45, 0), (1, 1, 1)))
mc('L_MC_ls_xf', MC_P, MC_R, 6, ['S'], 28, ls_xf=((0, 1, 0), mk.quat_euler_deg(0, 0, 30), (2, 2, 2)))
mc('L_MC_two_src', MC_P, MC_R, 6, ['S'], 28, n_src=2)
mc('L_MC_growth_frac', MC_P, MC_R, 5.5, ['S'], 28)

# --- Z: the zen generator ---
zen = json.load(open(ZEN))
ZG = next(g for g in zen['generators'] if g['id'] == 'lab_spiralis_lucifera')


def zen_gen(derandomize, growth, params=None, pulse=False):
    g = copy.deepcopy(ZG)
    g['id'] = 'ls'
    g['growth'] = growth
    g['modules'] = {s: {"datablock": U('db_mod_' + s), "align": "tangent"} for s in MODULES}
    if params:
        g['params'] = dict(g['params'], **params)
    if not pulse:
        g['pulse'] = dict(g['pulse'], enabled=False)
    g['render'] = dict(g['render'])
    g['render'].pop('material', None)
    for p in g['pens'].values():
        p.pop('material', None)
    if derandomize:
        rules, seen = [], set()
        for line in g['rules'].split('\n'):
            body, weight = line, None
            m2 = re.search(r':([0-9.]+)$', line)
            if m2 and '=' in line[:m2.start()]:
                body, weight = line[:m2.start()], m2.group(1)
            head = body.split('=')[0]
            if weight is not None:
                if head in seen:
                    continue
                seen.add(head)
            rules.append(body.replace('_rnd', '0.5'))
        g['rules'] = '\n'.join(rules)
        g['premise'] = g['premise'].replace('_rnd', '0.5')
    return g


for g in [1.84, 3, 5, 8, 12, 18, 25]:
    add('L_Z_det_%g' % g, scene(zen_gen(True, g)), level=2)
    add('L_Z_rnd_%g' % g, scene(zen_gen(False, g)), level=2 if g in (5, 25) else 1)
for g in [5, 25]:
    add('L_Z_det_wilt_%g' % g, scene(zen_gen(True, g, {"wilt": 1})), level=2)
    add('L_Z_det_wilt_half_%g' % g, scene(zen_gen(True, g, {"wilt": 0.5})), level=1)
    add('L_Z_det_bloom_%g' % g, scene(zen_gen(True, g, {"bloom_lift": 1})), level=1)
for g in [12.25, 12.5, 12.75, 13]:
    add('L_Z_det_step_%g' % g, scene(zen_gen(True, g)), level=1)
add('L_Z_pulse', scene(zen_gen(False, 25, pulse=True)), times=PT, level=1)

open(P + '/batch_l1.txt', 'w').write('\n'.join(lines) + '\n')
print(len(lines), 'L-system probes')

# ===== round L2: open questions =====
lines_l1 = lines
lines = []
probe('L2_trop_T2', '&(90)T(2)FS', values={"tropism": 0.5})
probe('L2_trop_Tm1', '&(90)T(-1)FS', values={"tropism": 0.5})
probe('L2_trop_T05', '&(90)T(0.5)FS', values={"tropism": 0.5})
probe('L2_trop_30', '&(30)T(1)FS', values={"tropism": 0.5})
probe('L2_trop_up', 'T(1)FS', values={"tropism": 0.5})
probe('L2_trop_chain', '&(90)TFTFTFS', values={"tropism": 0.3})
probe('L2_grow_move_arg', 'A', 'A=F(2)SA', growth=2.5, values={"growMove": True})
probe('L2_grow_scale_arg', 'A', 'A=FS(2)A', growth=2.5, values={"growScale": True})
probe('L2_grow_angle_arg', 'A', 'A=+(30)FSA', growth=2.5, values={"growAngle": True})
probe('L2_grow_tropism', 'A', 'A=&(90)TFSA', growth=2.5, values={"growAngle": True, "tropism": 0.5})
probe('L2_grow_offset', 'A', 'A=M(1,1,0)SA', growth=2.5, values={"growMove": True})
probe('L2_return_branch', 'F[+FF/(30)RFS]FE')
probe('L2_return_nested', 'F[+F[-FRFS]FE]FK')
P12 = 'F[$W^(12)' + 'F' * 12 + ']FS'
for waves, sub, ct in [(3, 4, 'bspline'), (1, 4, 'bspline'), (3, 1, 'catmull_rom'), (2.5, 1, 'catmull_rom'), (0.5, 1, 'catmull_rom'), (3, 2, 'catmull_rom')]:
    probe('L2_ruffle_w%g_%s%d' % (waves, ct[:2], sub), P12, pens=pen(fold=0, columns=5, width=1, ruffle={"amplitude": 0.3, "waves": waves, "phase": 0}),
          render=SW, curve={"type": ct, "subdivisions": sub}, level=2)
PCURVE = 'F[$W^(12)F+(20)F/(40)&(15)F-(10)F]FS'
probe('L2_pen_curve_1', PCURVE, pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L2_pen_curve_bs4', PCURVE, pens=pen(fold=0, columns=3, width=1), render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L2_pen_fold_ruffle', P12, pens=pen(fold=12, columns=5, width=1, ruffle={"amplitude": 0.3, "waves": 1, "phase": 0}), render=SW, level=2)
probe('L2_pen_width_change', 'F[$W^(12)F!(0.5)FF!(2)F]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L2_zero_mid', 'FF(0)FS', render=SW, level=2)
probe('L2_zero_end', 'FFF(0)S', render=SW, level=2)
probe('L2_zero_start', 'F(0)FFS', render=SW, level=2)
probe('L2_zero_all', 'F(0)F(0)S', render=SW, level=2)
probe('L2_zero_bs4', 'FF(0)F(0)FS', render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L2_zero_pen', 'F[$W^(12)FF(0)F]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L2_zero_pen_all', 'F[$W^(12)F(0)F(0)]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L2_branch_bs4', 'FF[+FF]FF', render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L2_branch_cr4', 'FF[+FF]FF', render=SW, curve={"type": "catmull_rom", "subdivisions": 4}, level=2)
probe('L2_curve_bend_cr4', PATH, render=SW, curve={"type": "catmull_rom", "subdivisions": 4}, level=2)
probe('L2_taper_bend_bs4', PATH, render=dict(SW, taper=TAPER), curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L2_uneven_bs4', 'F(0.2)F(2)+F(0.5)FS', render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
probe('L2_caps_branch', 'F[+FS]FE', render=dict(SW, capEnds=True), level=2)
probe('L2_sweep_r8_bs4', PATH, render=dict(SW, radial=8, capEnds=True), curve={"type": "bspline", "subdivisions": 4}, level=2)
open(P + '/batch_l2.txt', 'w').write('\n'.join(lines) + '\n')
print(len(lines), 'L2 probes')
lines = lines_l1

# ===== round L3 =====
lines_keep = lines
lines = []
probe('L3_trop_roll', '/(30)&(40)T(1)FS', values={"tropism": 0.5})
probe('L3_trop_roll2', '+(30)&(60)/(20)T(2)FS', values={"tropism": 0.3})
probe('L3_pen_roll', 'F[/(60)W^(12)FF]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L3_pen_turn', 'F[+(45)&(30)W^(12)FF]FS', pens=pen(fold=0, columns=3, width=1), render=SW, level=2)
probe('L3_tube_roll', '/(60)&(30)FFS', render=SW, level=2)
probe('L3_tube_down', '&(180)FFS', render=SW, level=2)
probe('L3_ruffle_bs4_dense', 'F[$W^(12)FF]FS', pens=pen(fold=0, columns=5, width=1, ruffle={"amplitude": 0.3, "waves": 3, "phase": 0}),
      render=SW, curve={"type": "bspline", "subdivisions": 4}, level=2)
ZEN_TRD = os.path.expanduser('~/Desktop/scenekit/reference/tride-projects/zen_5.1/zen_5.1_export.trd')
ZACT = 'act=0/set/timer_mode/enum/interval,0/set/work_total/number/1,1/fire/start,2/set/work_elapsed/number/0.1,3/set/work_elapsed/number/0.25,4/set/work_elapsed/number/0.5,5/set/pause/bool/true,7/set/pause/bool/false,11/set/work_elapsed/number/0.9,13/set/work_elapsed/number/1'
lines.append(f"{ZEN}|{P}/out/L3_zen_session.json|times=0,1.5,2.5,3.5,4.5,6,8,11.5,13.5,16;{ZACT};noinst=0;lsys=1;base={ZEN_TRD}")
open(P + '/batch_l3.txt', 'w').write('\n'.join(lines) + '\n')
print(len(lines), 'L3 probes')
lines = lines_keep
