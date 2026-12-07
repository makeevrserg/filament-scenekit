import copy, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mk

P = mk.PROBES
IN = os.path.join(P, 'in_e')
PROJ = os.path.expanduser('~/Desktop/scenekit/reference/tride-projects')
BUSY_TRD = PROJ + '/busy_6.1/busy_6.1_export.trd'
os.makedirs(IN, exist_ok=True)
lines = []
U = mk._u


def add(name, m, spec):
    p = os.path.join(IN, name + '.json')
    json.dump(m, open(p, 'w'))
    lines.append(f"{p}|{P}/out/{name}.json|{spec}")


def ts(a, b, step):
    out, i = [], 0
    while a + i * step <= b + 1e-9:
        out.append('%g' % round(a + i * step, 6))
        i += 1
    return out


def ticks(a, b):
    return ['%.6f' % (i / 60) for i in range(round(a * 60), round(b * 60) + 1)]


def spec(times, act=(), dt=None, extra=''):
    uniq = {round(float(t), 6): t for t in times}
    s = 'times=' + ','.join(uniq[t] for t in sorted(uniq))
    if act:
        s += ';act=' + ','.join(act)
    if dt:
        s += ';dt=%g' % dt
    return s + ';noinst=1' + extra


def uid(i):
    return U('needle%d' % i)


def k(t, v, interp=None, tin=None, tout=None, broken=None, vk='number'):
    d = {"time": t, "value": {"kind": vk, "value": v}}
    if interp:
        d['interpolation'] = interp
    if tin or tout:
        d['tangentMode'] = 'custom'
    if tin:
        d['tangentIn'] = {"dt": tin[0], "dv": tin[1]}
    if tout:
        d['tangentOut'] = {"dt": tout[0], "dv": tout[1]}
    if broken is not None:
        d['broken'] = broken
    return d


def lin(points):
    keys = []
    for i, (t, v) in enumerate(points):
        tin = tout = None
        if i > 0:
            tp, vp = points[i - 1]
            tin = (-(t - tp) / 3, -(v - vp) / 3)
        if i + 1 < len(points):
            tn, vn = points[i + 1]
            tout = ((tn - t) / 3, (vn - v) / 3)
        keys.append(k(t, v, 'spline', tin, tout, True))
    return keys


def const(v):
    return [k(0, v)]


def ch(prop, keys, vk='number'):
    return {"property": prop, "valueKind": vk, "keyframes": keys}


def nx(i, keys, prop='translation.x'):
    return {"target": '/node/' + uid(i), "channels": [ch(prop, keys)]}


def tl(tid, dur, objs, loop='loop'):
    return {"id": tid, "uuid": U('tl_' + tid), "name": tid, "fps": 30, "duration": dur, "loopMode": loop, "keyedObjects": objs}


def st(sid, clip, speed=1, loop='loop', **extra):
    s = {"id": sid, "uuid": U('st_' + sid + clip), "name": sid, "clipRef": clip, "speed": speed, "loopMode": loop,
         "propertyValues": {}, "captureMeta": {"capturedAt": "", "nodeRefs": []}}
    s.update(extra)
    return s


def tr(frm, to, when=(), exit=None, dur=0, pause=False, interp='linear', easing='ease-out', actions=None, tid=None):
    t = {"id": tid or ('%s_to_%s' % (frm, to)), "uuid": U('tr_%s_%s_%s' % (frm, to, tid)), "from": frm, "to": to, "when": list(when),
         "durationMs": dur, "pauseWhenExiting": pause, "interpolation": interp, "priority": 0, "easing": easing}
    if exit is not None:
        t['exitTime'] = {"kind": exit[0], "value": exit[1]}
    if actions:
        t['actions'] = actions
    return t


def fired(b):
    return {"kind": "fired", "bindingId": b}


def cmp(b, op, v, kind='number'):
    return {"kind": "comparison", "bindingId": b, "op": op, "value": {"kind": kind, "value": v}}


def expr(a):
    return {"kind": "expression", "ast": a}


def layer(lid, states, trans, init, weight=1, blend='override'):
    return {"id": lid, "name": lid, "states": states, "transitions": trans, "initialStateId": init, "weight": weight,
            "blendMode": blend, "rules": []}


def bind(bid, kind, default=None, options=()):
    d = {"kind": kind}
    if kind != 'trigger':
        d['value'] = default
    return {"id": bid, "uuid": U('b_' + bid), "kind": kind, "default": d, "options": list(options)}


STD_BINDINGS = [bind('go', 'trigger'), bind('go2', 'trigger'), bind('rst', 'trigger'), bind('flag', 'bool', False),
                bind('flag2', 'bool', False), bind('num', 'number', 0), bind('mode', 'enum', 'interval', ['interval', 'simple', 'off'])] + \
               [bind('o%d' % i, 'number', 0) for i in range(1, 17)] + [bind('ob%d' % i, 'bool', False) for i in range(1, 5)]


def sm_scene(layers, timelines, graph=None, n=4, events=(), bindings=None):
    m = mk.base()
    m['nodes'] = [mk.node('group', 'needle%d' % i, uid=uid(i)) for i in range(n)] + [mk.node('camera', 'CAM', t=(0, 0, 10), camera='camera_1')]
    m['timelines'] = copy.deepcopy(timelines)
    m['scene']['stateMachines'][0]['layers'] = layers
    m['bindings'] = STD_BINDINGS if bindings is None else bindings
    m['events'] = [{"id": e, "uuid": U('ev_' + e), "name": e, "payloadFields": []} for e in events]
    m['bindingsGraph'] = {"nodes": graph or {}}
    return m


def one(keys_or_objs, dur=4, loop='loop', state_loop='loop', speed=1, **st_extra):
    objs = keys_or_objs if isinstance(keys_or_objs[0], dict) and 'target' in keys_or_objs[0] else [nx(0, keys_or_objs)]
    return sm_scene([layer('l0', [st('a', 'tl0', speed, state_loop, **st_extra)], [], 'a')], [tl('tl0', dur, objs, loop)])


# T: key interpolation, needle = node 0 translation.x
T_TIMES = ts(0, 3.5, 0.05)
PTS = [(0, 0), (1, 1), (2, -1), (3, 0.5)]
add('T_none', one([k(t, v) for t, v in PTS]), spec(T_TIMES))
add('T_spline', one([k(t, v, 'spline') for t, v in PTS]), spec(T_TIMES))
add('T_step', one([k(t, v, 'step') for t, v in PTS]), spec(T_TIMES))
add('T_linear', one([k(t, v, 'linear') for t, v in PTS]), spec(T_TIMES))
add('T_spline_uneven', one([k(t, v, 'spline') for t, v in [(0, 0), (0.4, 2), (2, 1), (3, 3)]]), spec(T_TIMES))
add('T_spline_two', one([k(0, 0, 'spline'), k(2, 1, 'spline')]), spec(T_TIMES))
add('T_mix_step_first', one([k(0, 0, 'step'), k(1, 1, 'spline'), k(2, -1, 'spline'), k(3, 0.5, 'spline')]), spec(T_TIMES))
add('T_mix_step_second', one([k(0, 0, 'spline'), k(1, 1, 'step'), k(2, -1, 'spline'), k(3, 0.5, 'spline')]), spec(T_TIMES))
add('T_lin_custom', one(lin(PTS)), spec(T_TIMES))
add('T_custom', one([k(0, 0, 'spline', tout=(0.3, 1)), k(2, 1, 'spline', tin=(-0.5, 0), tout=(0.5, 0)), k(3, 0, 'spline')]), spec(T_TIMES))
add('T_custom_out_only', one([k(0, 0, 'spline', tout=(0.5, 2), broken=False), k(2, 1, 'spline'), k(3, 0, 'spline')]), spec(T_TIMES))
add('T_custom_in_only', one([k(0, 0, 'spline'), k(1.5, 1, 'spline', tin=(-0.5, -1), broken=False), k(3, 0, 'spline')]), spec(T_TIMES))
add('T_custom_broken', one([k(0, 0, 'spline'), k(1.5, 1, 'spline', tin=(-0.5, -1), tout=(0.3, 2), broken=True), k(3, 0, 'spline')]), spec(T_TIMES))
add('T_custom_long', one([k(0, 0, 'spline', tout=(1.5, 3)), k(1, 1, 'spline', tin=(-1.5, 0)), k(3, 0, 'spline')]), spec(T_TIMES))
add('T_custom_none', one([k(0, 0, tout=(0.5, 2)), k(2, 1, tin=(-0.5, 0)), k(3, 0)]), spec(T_TIMES))
add('T_single', one([k(0, 2)]), spec(['0', '0.5', '2']))
add('T_late_first', one([k(1, 1, 'spline'), k(2, 2, 'spline')]), spec(T_TIMES))
add('T_rot_y', one([nx(0, [k(0, 0), k(2, 1.5707963)], 'rotation.y')]), spec(ts(0, 2.5, 0.25)))
add('T_rot_xz', one([{"target": '/node/' + uid(0), "channels": [ch('rotation.x', [k(0, 0), k(2, 1.0)]), ch('rotation.z', [k(0, 0), k(2, 0.5)])]}]), spec(ts(0, 2.5, 0.25)))
add('T_scale', one([nx(0, [k(0, 1), k(2, 3)], 'scale.x'), nx(1, [k(0, 1, 'step'), k(1, 0, 'step')], 'scale.y')]), spec(ts(0, 2.5, 0.25)))
add('T_visible', one([{"target": '/node/' + uid(0), "channels": [ch('visible', [k(0, True, 'step', vk='bool'), k(1, False, 'step', vk='bool')], 'bool')]}]), spec(ts(0, 2.5, 0.25)))


def busy_props():
    busy = json.load(open(PROJ + '/busy_6.1/proj/manifest.json'))
    m = one([nx(0, [k(0, 0), k(2, 1)])])
    m['materialOverrides'] = [x for x in busy['materialOverrides'] if x['id'] == 'material_12_2']
    m['lights'] = [busy['lights'][0]]
    m['nodes'].append(mk.node('light', 'L1', light='light_1'))
    m['renderSettings'] = busy['renderSettings']
    eff, en = mk.effector('e1', {"type": "plain", "strength": 1, "position": [0, 0, 0], "rotation": [0, 0, 0], "scale": 0})
    m['effectors'] = [eff]
    m['nodes'].append(en)
    m['timelines'][0]['keyedObjects'] += [
        {"target": "/materialOverrides/material_12_2", "channels": [
            ch('emissiveStrength', [k(0, 0), k(2, 10)]),
            ch('emissive', [k(0, {"r": 1, "g": 0, "b": 0}, vk='color'), k(2, {"r": 0, "g": 0, "b": 1}, vk='color')], 'color'),
            ch('nodes/transform/inputs/translation', [k(0, [0, 0, 0], vk='vec3'), k(2, [5, 1, 0], vk='vec3')], 'vec3')]},
        {"target": "/lights/light_1", "channels": [ch('intensity', [k(0, 100), k(2, 300)])]},
        {"target": "/cameras/camera_1", "channels": [ch('aperture', [k(0, 1), k(2, 3)]), ch('yfov', [k(0, 1), k(2, 0.5)])]},
        {"target": "/render_settings", "channels": [ch('tone_mapping/saturation', [k(0, 1), k(2, 0)])]},
        {"target": "/effectors/e1", "channels": [ch('params/strength', [k(0, 0), k(2, 1)]), ch('params/position/1', [k(0, 0), k(2, 2)])]},
    ]
    return m


add('T_props', busy_props(), spec(ts(0, 2.5, 0.5)) + ';base=' + BUSY_TRD)

# P: playback, loop modes and speed (needle = clip time via linear keys 0..2)
RAMP = lin([(0, 0), (2, 2)])
P_TIMES = ts(0, 6, 0.1)
for tl_loop in ['loop', 'oneShot', 'pingPong']:
    for s_loop in ['loop', 'oneShot', 'pingPong']:
        add('P_tl_%s_st_%s' % (tl_loop, s_loop), one(RAMP, dur=2, loop=tl_loop, state_loop=s_loop), spec(P_TIMES))
add('P_dur3_keys2', one(RAMP, dur=3), spec(P_TIMES))
add('P_dur1.5_keys2', one(RAMP, dur=1.5), spec(P_TIMES))
add('P_dur3_keys2_once', one(RAMP, dur=3, loop='oneShot', state_loop='oneShot'), spec(P_TIMES))
for sp in [0.5, 2, 0, -1]:
    add('P_speed_%g' % sp, one(RAMP, dur=2, speed=sp), spec(P_TIMES))
add('P_dt5', one(RAMP, dur=2), spec(ts(0, 3, 0.1), dt=5))
add('P_dt50', one(RAMP, dur=2), spec(ts(0, 3, 0.1), dt=50))

# L: layers
TW = [tl('const1', 4, [nx(0, const(1))]), tl('ramp', 2, [nx(0, RAMP)]), tl('other', 4, [nx(1, const(5))]),
      tl('const3', 4, [nx(0, const(3)), nx(2, const(7))])]
L_TIMES = ts(0, 3, 0.25)
two = lambda w, blend='override', second='ramp': sm_scene([layer('l0', [st('a', 'const1')], [], 'a'), layer('l1', [st('b', second)], [], 'b', w, blend)], TW)
add('L_override', two(1), spec(L_TIMES))
add('L_weight_0.5', two(0.5), spec(L_TIMES))
add('L_weight_0', two(0), spec(L_TIMES))
add('L_other_node', two(1, second='other'), spec(L_TIMES))
add('L_additive', two(1, 'additive'), spec(L_TIMES))
add('L_additive_0.5', two(0.5, 'additive'), spec(L_TIMES))
m = sm_scene([layer('l0', [st('a', 'const1'), st('b', 'other')], [tr('a', 'b', [fired('go')])], 'a')], TW)
add('L_unkeyed_after_switch', m, spec(ts(0, 2, 0.25) + ticks(0.48, 0.56), ['0.5/fire/go']))
m = sm_scene([layer('l0', [st('a', 'const3'), st('b', 'other')], [tr('a', 'b', [fired('go')], dur=1000)], 'a')], TW)
add('L_unkeyed_crossfade', m, spec(ts(0, 2.5, 0.1), ['0.5/fire/go']))
m = sm_scene([layer('l0', [st('a', 'const1')], [], 'a', 0.5), layer('l1', [st('b', 'const3')], [], 'b', 0.5)], TW)
add('L_both_half', m, spec(L_TIMES))

# X: transitions
XT = [tl('c0', 4, [nx(0, const(0))]), tl('c1', 4, [nx(0, const(1))]), tl('c2', 4, [nx(0, const(2))]),
      tl('ramp2', 2, [nx(0, RAMP)]), tl('ramp4', 4, [nx(0, lin([(0, 0), (4, 4)]))]), tl('ramp1', 1, [nx(0, lin([(0, 0), (1, 1)]))]),
      tl('ramp2_once', 2, [nx(0, RAMP)], 'oneShot'), tl('short', 0.05, [nx(0, lin([(0, 0), (0.05, 0.05)]))])]
FINE = ticks(0.45, 0.6)
X_TIMES = ts(0, 3, 0.1) + FINE


def xs(states, trans, init='a', graph=None, events=(), extra_layers=()):
    return sm_scene([layer('l0', states, trans, init)] + list(extra_layers), XT, graph=graph, events=events)


add('X_fired', xs([st('a', 'ramp4'), st('b', 'c1')], [tr('a', 'b', [fired('go')])]), spec(X_TIMES, ['0.5/fire/go']))
add('X_fired_t0', xs([st('a', 'ramp4'), st('b', 'c1')], [tr('a', 'b', [fired('go')])]), spec(['0'] + ticks(0, 0.1), ['0/fire/go']))
add('X_fired_back_clip_restart', xs([st('a', 'ramp4'), st('b', 'c1')], [tr('a', 'b', [fired('go')]), tr('b', 'a', [fired('go2')])]),
    spec(ts(0, 3, 0.1) + ticks(0.95, 1.1), ['0.5/fire/go', '1/fire/go2']))
add('X_fired_two_layers', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [fired('go')])],
                             extra_layers=[layer('l1', [st('c', 'c0'), st('d', 'c2')], [tr('c', 'd', [fired('go')])], 'c')]), spec(X_TIMES, ['0.5/fire/go']))
add('X_chain_zero', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'b', [fired('go')]), tr('b', 'c')]), spec(X_TIMES, ['0.5/fire/go']))
add('X_none_noexit', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'b'), tr('b', 'c')]), spec(['0'] + ticks(0, 0.1)))
add('X_order', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'c', [fired('go')]), tr('a', 'b', [fired('go')])]), spec(X_TIMES, ['0.5/fire/go']))
for op, v in [('eq', 1), ('ne', 1), ('gt', 1), ('gte', 1), ('lt', 1), ('lte', 1), ('gt', 0.5)]:
    add('X_cmp_%s_%g' % (op, v), xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [cmp('num', op, v)])]),
        spec(X_TIMES, ['0.5/set/num/number/1', '1.5/set/num/number/2']))
add('X_cmp_bool', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool')]), tr('b', 'a', [cmp('flag', 'eq', False, 'bool')])]),
    spec(X_TIMES, ['0.5/set/flag/bool/true', '1/set/flag/bool/false']))
add('X_cmp_enum', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [cmp('mode', 'eq', 'off', 'enum')])]), spec(X_TIMES, ['0.5/set/mode/enum/off']))
add('X_cmp_and', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool'), fired('go')])]),
    spec(X_TIMES, ['0.5/fire/go', '1/set/flag/bool/true', '1.5/fire/go']))
add('X_expr', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')],
                 [tr('a', 'b', [expr("bindings.mode != 'off' && bindings.num >= 1")]), tr('b', 'c', [expr('bindings.flag && !bindings.flag2')])]),
    spec(X_TIMES, ['0.5/set/num/number/1', '1/set/flag/bool/true']))
for kind, v, clip in [('time', 100, 'ramp2'), ('time', 1000, 'ramp2'), ('time', 1.5, 'ramp2'), ('time', 100, 'short'), ('time', 0, 'ramp2'),
                      ('percent', 0, 'ramp2'), ('percent', 0.5, 'ramp2'), ('percent', 1, 'ramp2'), ('percent', 1, 'ramp2_once'),
                      ('percent', 50, 'ramp2')]:
    add('X_exit_%s_%g_%s' % (kind, v, clip), xs([st('a', clip), st('b', 'c1')], [tr('a', 'b', exit=(kind, v))]),
        spec(ts(0, 3, 0.05) + ticks(0, 0.2)))
add('X_exit_latched', xs([st('a', 'ramp2'), st('b', 'c1')], [tr('a', 'b', [fired('go')], exit=('percent', 0.5))]), spec(ts(0, 3, 0.05), ['0.2/fire/go']))
add('X_exit_cond_after', xs([st('a', 'ramp2'), st('b', 'c1')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool')], exit=('percent', 0.5))]),
    spec(ts(0, 3, 0.05), ['1.5/set/flag/bool/true']))
add('X_exit_loop_wrap', xs([st('a', 'ramp1'), st('b', 'c1')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool')], exit=('percent', 0.5))]),
    spec(ts(0, 3, 0.05), ['1.2/set/flag/bool/true']))
add('X_exit_time_cond', xs([st('a', 'ramp2'), st('b', 'c1')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool')], exit=('time', 100))]),
    spec(ts(0, 3, 0.05) + ticks(0.45, 0.6), ['0.5/set/flag/bool/true']))
XF_TIMES = ts(0, 3, 0.05)
for interp in ['linear', 'cubic']:
    for easing in ['ease-out', 'ease-in', 'ease-in-out', 'linear']:
        add('X_fade_%s_%s' % (interp, easing), xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [fired('go')], dur=1000, interp=interp, easing=easing)]),
            spec(XF_TIMES, ['0.5/fire/go']))
add('X_fade_bezier_easing', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [fired('go')], dur=1000, interp='cubic', easing={"x1": 0.5, "y1": 0, "x2": 1, "y2": 1})]),
    spec(XF_TIMES, ['0.5/fire/go']))
for pause in [False, True]:
    add('X_pause_%s' % pause, xs([st('a', 'ramp4'), st('b', 'c0')], [tr('a', 'b', [fired('go')], dur=1000, pause=pause)]), spec(XF_TIMES, ['1/fire/go']))
add('X_dest_clock', xs([st('a', 'c0'), st('b', 'ramp4')], [tr('a', 'b', [fired('go')], dur=1000)]), spec(XF_TIMES, ['0.5/fire/go']))
add('X_interrupt', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'b', [fired('go')], dur=1000), tr('b', 'c', [fired('go2')], dur=1000)]),
    spec(XF_TIMES, ['0.5/fire/go', '1/fire/go2']))
add('X_fade_back', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [fired('go')], dur=1000), tr('b', 'a', [fired('go2')], dur=1000)]),
    spec(XF_TIMES, ['0.5/fire/go', '1/fire/go2']))
add('X_action', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [fired('go')], actions=[
    {"kind": "viewModelChange", "binding_id": "num", "value": {"kind": "number", "value": 5}},
    {"kind": "viewModelChange", "binding_id": "flag", "value": {"kind": "bool", "value": True}}])]), spec(X_TIMES, ['0.5/fire/go']))
add('X_action_then_cond', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [
    tr('a', 'b', [fired('go')], actions=[{"kind": "viewModelChange", "binding_id": "flag", "value": {"kind": "bool", "value": True}}]),
    tr('b', 'c', [cmp('flag', 'eq', True, 'bool')])]), spec(X_TIMES, ['0.5/fire/go']))
add('X_onenter', xs([st('a', 'c0'), st('b', 'c1', onEnter=[{"kind": "reportEvent", "event_id": "ev1"}])], [tr('a', 'b', [fired('go')]), tr('b', 'a', [fired('go2')])], events=['ev1']),
    spec(X_TIMES, ['0.5/fire/go', '1/fire/go2', '1.5/fire/go']))
add('X_onenter_initial', xs([st('a', 'c0', onEnter=[{"kind": "reportEvent", "event_id": "ev1"}])], [], events=['ev1']), spec(['0', '0.1']))
TS_ACT = ['0.5/set/num/number/0.25', '1/set/num/number/0.5', '1.5/set/num/number/1', '2/set/num/number/1.5', '2.5/set/num/number/-0.25']
TS_TIMES = ts(0, 3, 0.25) + ticks(0.48, 0.55)
add('X_timesource', xs([st('a', 'ramp2', timeSource={"kind": "expression", "ast": "bindings.num"})], []), spec(TS_TIMES, TS_ACT))
add('X_timesource_speed2', xs([st('a', 'ramp2', speed=2, timeSource={"kind": "expression", "ast": "bindings.num"})], []), spec(TS_TIMES, TS_ACT))
add('X_timesource_once', xs([st('a', 'ramp2_once', loop='oneShot', timeSource={"kind": "expression", "ast": "bindings.num"})], []), spec(TS_TIMES, TS_ACT))
add('X_timesource_floor', xs([st('a', 'ramp2', timeSource={"kind": "expression", "ast": "floor(bindings.num * 2048) / 2048"})], []), spec(TS_TIMES, TS_ACT))


# G: bindings graph; outputs are written back into declared bindings o1.. / ob1..
def L(node, port='out'):
    return {"node": node, "port": port}


def gn(t, inputs=None, links=None, **extra):
    d = {"type": t, "version": 1}
    if inputs is not None:
        d['inputs'] = inputs
    if links is not None:
        d['links'] = links
    d.update(extra)
    return d


def gin(binding, src=None, nid=None):
    d = gn('input', input=binding)
    if src:
        d['links'] = {"value": src}
    return d


def out(g, i, src, prefix='o'):
    g['w_%s%d' % (prefix, i)] = gin('%s%d' % (prefix, i), src)


def formula(e, names=('num',), output='number'):
    return gn('formula', {"expression": e, "output": output}, {'bindings.' + n: L('in_' + n, 'value') for n in names})


def gscene(g, n=4, layers=None, timelines=None, events=()):
    for b in ['num', 'flag', 'flag2', 'mode', 'go', 'go2', 'rst']:
        g.setdefault('in_' + b, gin(b))
    return sm_scene(layers or [layer('l0', [st('a', 'c0')], [], 'a')], timelines or XT, graph=g, n=n, events=events)


G_ACT = ['0.5/set/num/number/0.75', '1/set/num/number/1.5', '1.5/set/num/number/-0.5', '2/set/num/number/1']
G_TIMES = ['0.25', '0.75', '1.25', '1.75', '2.25']
FA = ['if(bindings.num > 0.5, 10, 20)', 'remap(bindings.num, 0, 2, 10, 20)', 'pow(bindings.num, 2)', 'clamp(bindings.num, 0.2, 0.6)',
      'lerp(10, 20, bindings.num)', 'floor(bindings.num * 3) / 3', 'bindings.num * -1 + 0.3', 'min(bindings.num, 0.3) + max(bindings.num, 0.6)',
      'abs(bindings.num - 1)', 'sqrt(abs(bindings.num))', 'mod(bindings.num, 0.4)', 'smoothstep(0, 1, bindings.num)', 'sin(bindings.num) + cos(bindings.num)',
      'pi + tau + e + phi', '2 + 3 * 4 - 10 / 4', '(2 + 3) * -bindings.num']
g = {}
for i, e in enumerate(FA, 1):
    g['f%d' % i] = formula(e)
    out(g, i, L('f%d' % i))
add('G_formula_a', gscene(g), spec(G_TIMES, G_ACT))
FB = ['ceil(bindings.num)', 'round(bindings.num)', 'fract(bindings.num)', 'sign(bindings.num)', 'exp(bindings.num)', 'log(abs(bindings.num))', 'tan(bindings.num)',
      'atan2(bindings.num, 1)', 'step(0.5, bindings.num)', 'mix(10, 20, bindings.num)', 'rand(1)', 'sqrt(bindings.num)', 'mod(bindings.num, 0)',
      'remap(bindings.num, 0, 0, 1, 2)', 'smootherstep(0, 1, bindings.num)', 'saturate(bindings.num)']
g = {}
for i, e in enumerate(FB, 1):
    g['f%d' % i] = formula(e)
    out(g, i, L('f%d' % i))
add('G_formula_b', gscene(g), spec(G_TIMES, G_ACT))
FC = [("bindings.mode == 'off'", ('mode',)), ('bindings.flag && !bindings.flag2', ('flag', 'flag2')), ('bindings.num > 0.5 || false', ('num',)),
      ('bindings.num >= 0.75', ('num',)), ("if(bindings.mode == 'off', 1, 2)", ('mode',)), ('bindings.flag', ('flag',)), ('bindings.go', ('go',))]
g = {}
for i, (e, names) in enumerate(FC, 1):
    g['f%d' % i] = formula(e, names)
    out(g, i, L('f%d' % i))
FC_SPEC = spec(G_TIMES + ['1.0', '1.016667', '1.033333'], G_ACT + ['0.4/set/mode/enum/off', '0.9/set/flag/bool/true', '1/fire/go'])
add('G_formula_c', gscene(g), FC_SPEC)
g = {}
for i, (e, names) in enumerate(FC[:4], 1):
    g['fb%d' % i] = formula(e, names, 'bool')
    out(g, i, L('fb%d' % i), 'ob')
add('G_formula_bool', gscene(g), FC_SPEC)
g = {'f1': formula('bindings.num * 2', ())}
out(g, 1, L('f1'))
add('G_formula_unlinked', gscene(g), spec(G_TIMES, G_ACT))
NODES = [
    ('range_default', gn('range', {}, {"value": L('in_num', 'value')})),
    ('range_out2', gn('range', {"outMax": 2}, {"value": L('in_num', 'value')})),
    ('range_full', gn('range', {"inMin": 0.5, "inMax": 1, "outMin": 10, "outMax": 20}, {"value": L('in_num', 'value')})),
    ('range_clamp', gn('range', {"clamp": True, "inMin": 0, "inMax": 1, "outMin": 0, "outMax": 1}, {"value": L('in_num', 'value')})),
    ('range_rev', gn('range', {"outMax": -0.1, "outMin": 0.25}, {"value": L('in_num', 'value')})),
    ('math_default', gn('math', {"b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_add', gn('math', {"op": "add", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_sub', gn('math', {"op": "sub", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_mul', gn('math', {"op": "mul", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_div', gn('math', {"op": "div", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_max', gn('math', {"op": "max", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_min', gn('math', {"op": "min", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_abs', gn('math', {"op": "abs", "b": 0.4}, {"a": L('in_num', 'value')})),
    ('math_pow', gn('math', {"op": "pow", "b": 2}, {"a": L('in_num', 'value')})),
    ('math_b_only', gn('math', {"op": "max"}, {"b": L('in_num', 'value')})),
    ('value', gn('value', {"value": 0.9})),
]
g = {}
for i, (name, node) in enumerate(NODES, 1):
    g[name] = node
    out(g, i, L(name))
add('G_nodes_a', gscene(g), spec(G_TIMES, G_ACT))
NODES_B = [
    ('cmp_default', gn('compare', {"b": 1}, {"a": L('in_num', 'value')})),
    ('cmp_lt', gn('compare', {"op": "lt", "b": 1}, {"a": L('in_num', 'value')})),
    ('cmp_gt', gn('compare', {"op": "gt", "b": 1}, {"a": L('in_num', 'value')})),
    ('cmp_le', gn('compare', {"op": "le", "b": 1}, {"a": L('in_num', 'value')})),
    ('cmp_ge', gn('compare', {"op": "ge", "b": 1}, {"a": L('in_num', 'value')})),
    ('thr_default', gn('threshold', {}, {"value": L('in_num', 'value')})),
    ('thr_1', gn('threshold', {"threshold": 1}, {"value": L('in_num', 'value')})),
    ('sw_flag', gn('switch', {"on": 3, "off": 4}, {"condition": L('in_flag', 'value')})),
    ('sw_cmp', gn('switch', {"off": 0}, {"condition": L('cmp_default'), "on": L('in_num', 'value')})),
    ('sw_const_true', gn('switch', {"condition": True, "off": 0, "on": 7})),
    ('sw_unlinked_on', gn('switch', {}, {"condition": L('in_flag', 'value'), "off": L('in_num', 'value')})),
    ('cmp_as_num', gn('compare', {"b": 1}, {"a": L('in_num', 'value')})),
]
g = {}
for i, (name, node) in enumerate(NODES_B, 1):
    g[name] = node
    out(g, i, L(name))
for i, name in enumerate(['cmp_default', 'cmp_gt', 'thr_default', 'thr_1'], 1):
    out(g, i, L(name), 'ob')
add('G_nodes_b', gscene(g), spec(G_TIMES + ['1.0', '1.016667'], G_ACT + ['0.9/set/flag/bool/true', '1.6/set/flag/bool/false']))
for name, node in [('mix', gn('mix', {"a": 10, "b": 20}, {"t": L('in_num', 'value')})),
                   ('steps', gn('steps', {"steps": 4}, {"value": L('in_num', 'value')}))]:
    g = {name: node}
    out(g, 1, L(name))
    add('G_node_' + name, gscene(g), spec(G_TIMES, G_ACT))
g = {'cnt': gn('counter', None, {"count": L('in_go', 'value'), "reset": L('in_rst', 'value')}),
     'cnt_thr': gn('threshold', {"threshold": 1}, {"value": L('cnt')})}
out(g, 1, L('cnt'))
out(g, 1, L('cnt_thr'), 'ob')
CNT_ACT = ['0.2/fire/go', '0.4/fire/go', '0.6/fire/go', '0.8/fire/rst', '1/fire/go', '1.2/fire/go', '1.2/fire/rst']
add('G_counter', gscene(g), spec(ts(0, 1.5, 0.1) + ticks(0.18, 0.25), CNT_ACT))
g = {'tog': gn('toggle', {}, {"value": L('in_go', 'value')})}
out(g, 1, L('tog'), 'ob')
add('G_node_toggle', gscene(g), spec(ts(0, 1.5, 0.1), CNT_ACT))
SMOOTH = [
    ('sm_busy_a', {"damping": 22, "mass": 1, "mode": "spring", "stiffness": 120}),
    ('sm_steps', {"damping": 20, "duration": 3, "mode": "spring", "steps": 40, "stiffness": 5}),
    ('sm_slow', {"damping": 40, "duration": 20, "mode": "spring", "stiffness": 20}),
    ('sm_nomode', {"duration": 2}),
    ('sm_tween', {"mode": "tween", "duration": 1}),
    ('sm_tween_seconds', {"mode": "tween", "seconds": 1}),
    ('sm_stepped', {"mode": "stepped", "steps": 4, "duration": 1}),
    ('sm_spring_nodur', {"mode": "spring", "stiffness": 20, "damping": 10}),
    ('sm_spring_underdamped', {"mode": "spring", "stiffness": 100, "damping": 4, "mass": 1}),
]


def smooth_scene():
    g = {'tgt': gn('switch', {"on": 1, "off": 0}, {"condition": L('in_flag', 'value')})}
    for i, (name, inputs) in enumerate(SMOOTH, 1):
        g[name] = gn('smooth', inputs, {"value": L('tgt')})
        out(g, i, L(name))
    g['sm_const'] = gn('smooth', {"mode": "spring", "stiffness": 120, "damping": 22}, {"value": L('v1')})
    g['v1'] = gn('value', {"value": 1})
    out(g, 10, L('sm_const'))
    g['sm_num'] = gn('smooth', {"mode": "spring", "stiffness": 120, "damping": 22}, {"value": L('in_num', 'value')})
    out(g, 11, L('sm_num'))
    return gscene(g)


SM_ACT = ['0.5/set/flag/bool/true', '3/set/flag/bool/false', '0.2/set/num/number/5']
for dt in [16.6667, 5, 50]:
    add('G_smooth_dt%g' % round(dt), smooth_scene(), spec(ts(0, 5, 0.05), SM_ACT, dt=dt))
add('G_smooth_ticks', smooth_scene(), spec(ticks(0, 1.2), SM_ACT))


def cycle_scene(keyed):
    g = {'c_v': gn('value', {"value": 0.1}),
         'c_prop': gn('property', None, {"translation/0": L('c_add')}, target='/node/' + uid(0), ports=['translation/0']),
         'c_add': gn('math', {"op": "add"}, {"a": L('c_v'), "b": L('c_prop', 'translation/0')})}
    tls = [tl('k', 4, [nx(0, lin([(0, 1), (4, 5)]))] if keyed else [nx(1, const(0))])]
    return gscene(g, layers=[layer('l0', [st('a', 'k')], [], 'a')], timelines=tls)


for keyed in [False, True]:
    for dt in [16.6667, 50]:
        extra = ticks(0, 0.1) if dt < 20 else ts(0, 0.2, 0.05)
        add('G_cycle_%s_dt%d' % ('keyed' if keyed else 'free', round(dt)), cycle_scene(keyed), spec(ts(0, 1, 0.1) + extra, dt=dt))


def ports_scene():
    g = {'v2': gn('value', {"value": 2}), 'v90': gn('value', {"value": 90}), 'v3': gn('value', {"value": 3}), 'v05': gn('value', {"value": 0.5}),
         'p_scale': gn('property', None, {"scale": L('v2')}, target='/node/' + uid(0), ports=['scale']),
         'p_rot': gn('property', None, {"rotation/y": L('v90')}, target='/node/' + uid(1), ports=['rotation/y']),
         'p_tr': gn('property', None, {"translation/2": L('v3')}, target='/node/' + uid(2), ports=['translation/2']),
         'p_s1': gn('property', None, {"scale/1": L('v05')}, target='/node/' + uid(3), ports=['scale/1'])}
    return gscene(g)


add('G_ports', ports_scene(), spec(['0', '0.1']))


def order_scene():
    g = {'o_f': formula('bindings.num * 2'),
         'o_p': gn('property', None, {"translation/0": L('o_f')}, target='/node/' + uid(1), ports=['translation/0'])}
    out(g, 1, L('o_f'))
    layers = [layer('l0', [st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [cmp('o1', 'gt', 0.5)])], 'a'),
              layer('l1', [st('ts', 'ramp2', timeSource={"kind": "expression", "ast": "bindings.o1"})], [], 'ts')]
    tls = XT + [tl('ramp2n2', 2, [nx(2, RAMP)])]
    layers[1]['states'][0]['clipRef'] = 'ramp2n2'
    return gscene(g, layers=layers, timelines=tls)


add('G_order', order_scene(), spec(ticks(0.45, 0.6), ['0.5/set/num/number/0.5']))


def prop_scene():
    busy = json.load(open(PROJ + '/busy_6.1/proj/manifest.json'))
    g = {'pe': gn('property', None, {"params/strength": L('in_num', 'value')}, target='/effectors/e1', ports=['params/strength']),
         'pm': gn('property', None, {"emissiveStrength": L('pm_add')}, target='/materialOverrides/material_12_2', ports=['emissiveStrength']),
         'pm_add': gn('math', {"op": "add"}, {"a": L('in_num', 'value'), "b": L('pm', 'emissiveStrength')}),
         'pl': gn('property', None, {"intensity": L('pl_mul')}, target='/lights/light_1', ports=['intensity']),
         'pl_mul': gn('math', {"op": "mul"}, {"a": L('in_num', 'value'), "b": L('pl', 'intensity')})}
    m = gscene(g)
    m['materialOverrides'] = [x for x in busy['materialOverrides'] if x['id'] == 'material_12_2']
    m['lights'] = [busy['lights'][0]]
    m['nodes'].append(mk.node('light', 'L1', light='light_1'))
    eff, en = mk.effector('e1', {"type": "plain", "strength": 1, "position": [0, 1, 0], "rotation": [0, 0, 0], "scale": 0})
    m['effectors'] = [eff]
    m['nodes'].append(en)
    m['timelines'][0]['keyedObjects'].append({"target": "/materialOverrides/material_12_2", "channels": [ch('emissiveStrength', [k(0, 10)])]})
    return m


add('G_props', prop_scene(), spec(['0', '0.25', '0.75', '1.25'], G_ACT) + ';base=' + BUSY_TRD)
g = {'w': formula('bindings.num + 1')}
out(g, 1, L('w'))
add('G_input_write_vs_set', gscene(g), spec(['0.25', '0.75'], ['0.5/set/o1/number/9']))

# Z: enum discovery (expected to fail; the loader error lists the variants)
def bad(name, mutate):
    m = sm_scene([layer('l0', [st('a', 'tl0'), st('b', 'tl0')], [tr('a', 'b', [fired('go')])], 'a')], [tl('tl0', 2, [nx(0, [k(0, 0), k(1, 1)])])],
                 graph={'v': gn('value', {"value": 1}), 'sm': gn('smooth', {"mode": "spring"}, {"value": L('v')}), 'mm': gn('math', {"op": "add"}, {"a": L('v')})})
    mutate(m)
    add('Z_' + name, m, spec(['0']))


SM0 = lambda m: m['scene']['stateMachines'][0]['layers'][0]
bad('interp', lambda m: m['timelines'][0]['keyedObjects'][0]['channels'][0]['keyframes'][0].update(interpolation='zzz'))
bad('tangentMode', lambda m: m['timelines'][0]['keyedObjects'][0]['channels'][0]['keyframes'][0].update(tangentMode='zzz'))
bad('valueKind', lambda m: m['timelines'][0]['keyedObjects'][0]['channels'][0].update(valueKind='zzz'))
bad('tl_loop', lambda m: m['timelines'][0].update(loopMode='zzz'))
bad('state_loop', lambda m: SM0(m)['states'][0].update(loopMode='zzz'))
bad('blend', lambda m: SM0(m).update(blendMode='zzz'))
bad('trans_interp', lambda m: SM0(m)['transitions'][0].update(interpolation='zzz'))
bad('easing', lambda m: SM0(m)['transitions'][0].update(easing='zzz'))
bad('exit_kind', lambda m: SM0(m)['transitions'][0].update(exitTime={"kind": "zzz", "value": 1}))
bad('cond_kind', lambda m: SM0(m)['transitions'][0].update(when=[{"kind": "zzz", "bindingId": "go"}]))
bad('cond_op', lambda m: SM0(m)['transitions'][0].update(when=[cmp('num', 'zzz', 1)]))
bad('action', lambda m: SM0(m)['transitions'][0].update(actions=[{"kind": "zzz"}]))
bad('timesource', lambda m: SM0(m)['states'][0].update(timeSource={"kind": "zzz"}))
bad('onenter', lambda m: SM0(m)['states'][0].update(onEnter=[{"kind": "zzz"}]))
bad('node_type', lambda m: m['bindingsGraph']['nodes'].update(zz=gn('zzz')))
bad('smooth_mode', lambda m: m['bindingsGraph']['nodes']['sm']['inputs'].update(mode='zzz'))
bad('math_op', lambda m: m['bindingsGraph']['nodes']['mm']['inputs'].update(op='zzz'))
bad('compare_op', lambda m: m['bindingsGraph']['nodes'].update(cc=gn('compare', {"op": "zzz"}, {"a": L('v')})))

# S2: whole-scene scenarios (node worlds over time, no instance dump)
SCENES = {'busy_6.1': 'busy_6.1_export.trd', 'hardwork_9.1': 'hardwork_9.1_export.trd', 'busy_onboarding_1.7': 'busy_onboarding_1.7.trd',
          'zen_5.1': 'zen_5.1_export.trd'}
S_TIMES = ts(0, 16, 0.25)
SESSION = ['1/fire/start', '2/set/work_elapsed/number/0.1', '3/set/work_elapsed/number/0.25', '4/set/work_elapsed/number/0.5',
           '5/set/pause/bool/true', '7/set/pause/bool/false', '8/set/work_rest/bool/true', '10/set/work_rest/bool/false',
           '11/set/work_elapsed/number/0.9', '12/set/work_elapsed/number/1', '14/fire/exit']
SCEN = {
    'busy_6.1': {'idle': [], 'session': SESSION, 'off': ['0/set/timer_mode/enum/off'] + SESSION,
                 'simple': ['0/set/timer_mode/enum/simple'] + SESSION},
    'hardwork_9.1': {'idle': [], 'session': SESSION, 'off': ['0/set/timer_mode/enum/off'] + SESSION},
    'busy_onboarding_1.7': {'idle': []},
    'zen_5.1': {'idle': [], 'session': ['0/set/timer_mode/enum/interval', '0/set/work_total/number/1'] + SESSION[:-1] + ['13/fire/finish', '14.5/fire/exit'],
                'off': ['0/set/timer_mode/enum/off', '1/fire/start', '3/set/card/bool/true', '5/set/card/bool/false', '6/set/settings/bool/true',
                        '8/set/settings/bool/false', '10/fire/finish', '14/fire/exit']},
}
scene_lines = []
for scene, trd in SCENES.items():
    for name, act in SCEN[scene].items():
        sp = spec(S_TIMES, act) + ';base=%s/%s/%s' % (PROJ, scene, trd)
        scene_lines.append(f"{PROJ}/{scene}/proj/manifest.json|{P}/out/S2_{scene}_{name}.json|{sp}")


# E2: follow-ups to round E1
e1_count = len(lines)
for i, e in enumerate(['round(bindings.num)', 'fract(bindings.num)', 'sign(bindings.num)', 'exp(bindings.num)', 'log(abs(bindings.num) + 1)',
                       'tan(bindings.num)', 'atan2(bindings.num, 1)', 'step(0.5, bindings.num)', 'rand(1)', 'sqrt(bindings.num)', 'mod(bindings.num, 0)',
                       'remap(bindings.num, 0, 0, 1, 2)', 'smootherstep(0, 1, bindings.num)', 'saturate(bindings.num)', 'remap(bindings.num, 0, 2, 20, 10)',
                       'remap(bindings.num, 2, 0, 10, 20)', 'clamp(bindings.num, 0.6, 0.2)', 'smoothstep(1, 0, bindings.num)', 'pow(bindings.num, 0.5)',
                       '1 / bindings.num', 'min(bindings.num, 1, 0.3)', 'lerp(10, 20, bindings.num * 3)', 'abs(bindings.num) % 0.4', 'bindings.num ^ 2']):
    g = {'f1': formula(e)}
    out(g, 1, L('f1'))
    add('G_fn_%02d' % i, gscene(g), spec(G_TIMES + ['2.75'], G_ACT + ['2.5/set/num/number/0']))
for clip in ['ramp2', 'ramp2_once']:
    add('X_none_noexit_%s' % clip, xs([st('a', clip, loop='oneShot' if 'once' in clip else 'loop'), st('b', 'c1')], [tr('a', 'b')]),
        spec(ts(0, 5, 0.05)))
add('X_latch_cross', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool')]), tr('b', 'c', [fired('go')])]),
    spec(ts(0, 2, 0.05), ['0.2/fire/go', '0.5/set/flag/bool/true']))
add('X_latch_exit_two', xs([st('a', 'ramp2'), st('b', 'c1'), st('c', 'c2')],
                           [tr('a', 'b', [fired('go')], exit=('percent', 0.5)), tr('a', 'c', [fired('go2')])]), spec(ts(0, 2, 0.05), ['0.2/fire/go', '0.6/fire/go2']))
add('X_latch_cond_drop', xs([st('a', 'ramp2'), st('b', 'c1')], [tr('a', 'b', [cmp('flag', 'eq', True, 'bool')], exit=('percent', 0.5))]),
    spec(ts(0, 2, 0.05), ['0.2/set/flag/bool/true', '0.4/set/flag/bool/false']))
for kind, v, clip, loop in [('percent', 1, 'ramp1', 'loop'), ('percent', 0.999, 'ramp2', 'loop'), ('time', 2000, 'ramp2', 'loop'),
                            ('time', 2000, 'ramp2_once', 'oneShot'), ('percent', 1, 'ramp2', 'pingPong'), ('time', 1500, 'ramp1', 'loop')]:
    add('X_exit2_%s_%g_%s_%s' % (kind, v, clip, loop), xs([st('a', clip, loop=loop), st('b', 'c1')], [tr('a', 'b', exit=(kind, v))]),
        spec(ts(0, 3, 0.05) + ticks(0.95, 1.05) + ticks(1.95, 2.05)))
add('X_exit2_speed2', xs([st('a', 'ramp2', speed=2), st('b', 'c1')], [tr('a', 'b', exit=('time', 500))]), spec(ticks(0, 0.6)))
add('X_fade_hold', xs([st('a', 'c0'), st('b', 'c1')], [tr('a', 'b', [fired('go')], dur=1000, interp='hold')]), spec(XF_TIMES, ['0.5/fire/go']))
XT_VIS = [tl('v_on', 4, [{"target": '/node/' + uid(0), "channels": [ch('visible', [k(0, True, vk='bool')], 'bool'), ch('translation.x', const(0))]}]),
          tl('v_off', 4, [{"target": '/node/' + uid(0), "channels": [ch('visible', [k(0, False, vk='bool')], 'bool'), ch('translation.x', const(1))]}])]
m = sm_scene([layer('l0', [st('a', 'v_on'), st('b', 'v_off')], [tr('a', 'b', [fired('go')], dur=1000)], 'a')], XT_VIS)
add('X_fade_bool', m, spec(XF_TIMES, ['0.5/fire/go']))
m = sm_scene([layer('l0', [st('a', 'c1')], [], 'a'), layer('l1', [st('b', 'c0'), st('c', 'c2')], [tr('b', 'c', [fired('go')], dur=1000)], 'b')], XT)
add('L_fade_over_layer', m, spec(XF_TIMES, ['0.5/fire/go']))
g = {'sd': gn('smooth', {"mode": "spring"}, {"value": L('tgt')}), 'tgt': gn('switch', {"on": 1, "off": 0}, {"condition": L('in_flag', 'value')}),
     'sm_mass': gn('smooth', {"mode": "spring", "stiffness": 120, "damping": 22, "mass": 3}, {"value": L('tgt')})}
out(g, 1, L('sd'))
out(g, 2, L('sm_mass'))
add('G_spring_defaults', gscene(g), spec(ticks(0, 1.5), ['0.5/set/flag/bool/true']))
open(P + '/batch_e2.txt', 'w').write('\n'.join(lines[e1_count:]) + '\n')
lines = lines[:e1_count]

# E3: rest pose, exit overshoot, exit times during a crossfade
e2_end = len(lines)
add('X_rest_vs_hold', sm_scene([layer('l0', [st('a', 'r1'), st('b', 'o1')], [tr('a', 'b', [fired('go')])], 'a')],
             [tl('r1', 1, [nx(0, lin([(0, 0), (1, 1)]))]), tl('o1', 1, [nx(1, const(5))])]), spec(ts(0, 1.5, 0.05), ['0.5/fire/go']))
add('X_rest_second_state', sm_scene([layer('l0', [st('a', 'z0'), st('b', 'r2'), st('c', 'o1')], [tr('a', 'b', [fired('go')]), tr('b', 'c', [fired('go2')])], 'a')],
                                    [tl('z0', 1, [nx(1, const(3))]), tl('r2', 2, [nx(0, lin([(0, 1), (2, 3)]))]), tl('o1', 1, [nx(1, const(5))])]),
    spec(ts(0, 2, 0.05), ['0.5/fire/go', '1/fire/go2']))
add('X_fade_block_exit', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'b', [fired('go')], dur=1000), tr('b', 'c', exit=('time', 100))]),
    spec(ts(0, 2.5, 0.05) + ticks(0.55, 0.7) + ticks(1.45, 1.6), ['0.5/fire/go']))
add('X_fade_block_exit_cond', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')],
                                 [tr('a', 'b', [fired('go')], dur=1000), tr('b', 'c', [cmp('flag', 'eq', True, 'bool')], exit=('time', 100))]),
    spec(ts(0, 2.5, 0.05) + ticks(1.45, 1.6), ['0.5/fire/go', '0.8/set/flag/bool/true']))
add('X_fade_trigger_during', xs([st('a', 'c0'), st('b', 'c1'), st('c', 'c2')], [tr('a', 'b', [fired('go')], dur=1000), tr('b', 'c', [fired('go2')], exit=('time', 100))]),
    spec(ts(0, 2.5, 0.05), ['0.5/fire/go', '0.8/fire/go2']))
for v in [990, 975]:
    add('X_overshoot_time%d' % v, xs([st('a', 'ramp4'), st('b', 'ramp4')], [tr('a', 'b', exit=('time', v))]), spec(ts(0, 2, 0.05) + ticks(0.95, 1.1)))
add('X_overshoot_percent', xs([st('a', 'ramp2'), st('b', 'ramp4')], [tr('a', 'b', exit=('percent', 0.49))]), spec(ts(0, 2, 0.05) + ticks(0.95, 1.1)))
add('X_overshoot_end_speed', xs([st('a', 'ramp1', speed=0.7), st('b', 'ramp4')], [tr('a', 'b')]), spec(ts(0, 3, 0.05) + ticks(1.4, 1.5)))
open(P + '/batch_e3.txt', 'w').write('\n'.join(lines[e2_end:]) + '\n')
lines = lines[:e2_end]

# E5: crossfade into a moving destination (hardwork meteor_mat state_1 -> state_8)
e3_end = len(lines)
for pause in [False, True]:
    for interp in ['linear', 'cubic']:
        add('X_fade_dest_%s_%s' % ('pause' if pause else 'run', interp),
            xs([st('a', 'c0'), st('b', 'ramp4')], [tr('a', 'b', [fired('go')], dur=1000, pause=pause, interp=interp)]),
            spec(ts(0, 2, 0.05), ['0.5/fire/go']))
add('X_fade_dest_pause_src_ramp', xs([st('a', 'ramp4'), st('b', 'ramp4')], [tr('a', 'b', [fired('go')], dur=1000, pause=True, interp='cubic')]),
    spec(ts(0, 2.5, 0.05), ['0.5/fire/go']))
open(P + '/batch_e5.txt', 'w').write('\n'.join(lines[e3_end:]) + '\n')
lines = lines[:e3_end]
open(P + '/batch_e1.txt', 'w').write('\n'.join(lines) + '\n')
open(P + '/batch_e1_scenes.txt', 'w').write('\n'.join(scene_lines) + '\n')
smoke = [l for l in lines if any('/out/%s.json' % n in l for n in ('T_spline', 'X_fired', 'G_nodes_a', 'G_formula_a', 'T_props', 'Z_node_type'))]
smoke += [l for l in scene_lines if '/S2_busy_onboarding_1.7_idle.json' in l]
open(P + '/batch_e_smoke.txt', 'w').write('\n'.join(smoke) + '\n')
print(len(lines), 'isolated probes,', len(scene_lines), 'scene scenarios,', len(smoke), 'smoke')
