import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mk

P = mk.PROBES
IN = os.path.join(P, 'in_e')
U = mk._u
lines = []


def uid(i):
    return U('needle%d' % i)


def k(t, v):
    return {"time": t, "value": {"kind": "number", "value": v}}


def tl(tid, dur, keys, loop='loop'):
    return {"id": tid, "uuid": U('tl_' + tid), "name": tid, "fps": 30, "duration": dur, "loopMode": loop,
            "keyedObjects": [{"target": '/node/' + uid(0), "channels": [{"property": "translation.x", "valueKind": "number", "keyframes": keys}]}]}


def st(sid, clip, loop='loop'):
    return {"id": sid, "uuid": U('st_' + sid + clip), "name": sid, "clipRef": clip, "speed": 1, "loopMode": loop,
            "propertyValues": {}, "captureMeta": {"capturedAt": "", "nodeRefs": []}}


def tr(frm, to, exit=None, dur=0, pause=False, interp='linear'):
    t = {"id": '%s_to_%s' % (frm, to), "uuid": U('trx_%s_%s' % (frm, to)), "from": frm, "to": to, "when": [], "durationMs": dur,
         "pauseWhenExiting": pause, "interpolation": interp, "priority": 0, "easing": "ease-out"}
    if exit is not None:
        t['exitTime'] = {"kind": exit[0], "value": exit[1]}
    return t


def scene(trans, a_loop='loop'):
    m = mk.base()
    m['nodes'] = [mk.node('group', 'needle%d' % i, uid=uid(i)) for i in range(2)] + [mk.node('camera', 'CAM', t=(0, 0, 10), camera='camera_1')]
    m['timelines'] = [tl('ta', 1, [k(0, 0), k(1, 1)]), tl('tb', 1, [k(0, 5), k(1, 5)])]
    m['scene']['stateMachines'][0]['layers'] = [{"id": "l0", "name": "l0", "states": [st('a', 'ta', a_loop), st('b', 'tb')],
                                                 "transitions": trans, "initialStateId": "a", "weight": 1, "blendMode": "override", "rules": []}]
    return m


def add(name, m):
    p = os.path.join(IN, name + '.json')
    json.dump(m, open(p, 'w'))
    times = ','.join('%.6f' % (i / 60) for i in range(50, 150, 2))
    lines.append(f"{p}|{P}/out/{name}.json|times={times};noinst=1")


add('X_endpause_loop', scene([tr('a', 'b', dur=1000, pause=True)]))
add('X_endpause_cubic', scene([tr('a', 'b', dur=1000, pause=True, interp='cubic')]))
add('X_endrun_loop', scene([tr('a', 'b', dur=1000, pause=False)]))
add('X_endpause_percent1', scene([tr('a', 'b', exit=('percent', 1), dur=1000, pause=True)]))
add('X_endpause_once', scene([tr('a', 'b', dur=1000, pause=True)], a_loop='oneShot'))
open(P + '/batch_x.txt', 'w').write('\n'.join(lines) + '\n')
print(len(lines), 'X probes')
