import copy, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mk

P = mk.PROBES
IN = os.path.join(P, 'in_bend')
os.makedirs(IN, exist_ok=True)
lines = []
BUSY = dict(type='bend', size=[8, 8, 8], alignment='posY', mode='limited', strength=1139, angle=0, keepLength=True, origin='bottom')


def scene(params, radius=1.0, segments=16, mesh_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1)), def_xf=((0, 0, 0), (0, 0, 0, 1), (1, 1, 1))):
    m = mk.base()
    db = mk.sphere('bend_src', radius)
    db['procedural']['segments'] = segments
    m['datablocks'] = [db]
    t, r, s = mesh_xf
    dt, dr, ds = def_xf
    mesh = mk.node('mesh', 'bent', t=t, r=r, s=s, children=[1], datablock=db['uid'])
    deformer = mk.node('deformer', 'Bend 1', t=dt, r=dr, s=ds, deformer='bend_1')
    cam = mk.node('camera', 'CAM', t=(0, 0, 10), camera='camera_1')
    m['nodes'] = [mesh, deformer, cam]
    m['deformers'] = [{"id": "bend_1", "uuid": mk._u('bend_1'), "name": "Bend 1", "enabled": True, "params": params}]
    m['timelines'][0]['keyedObjects'] = [{"target": "/node/" + cam['uid'], "channels": [{"property": "translation.z", "valueKind": "number",
                                                                                        "keyframes": [{"time": 0, "value": {"kind": "number", "value": 10}}]}]}]
    return m, db['uid']


def add(name, params, **kw):
    m, uid = scene(params, **kw)
    p = os.path.join(IN, name + '.json')
    json.dump(m, open(p, 'w'))
    lines.append(f"{p}|{P}/out/{name}.json|times=0;noinst=1;deformed=1;meshes={uid};deformbase={P}/out/{name}.json")


def bend(**kw):
    p = copy.deepcopy(BUSY)
    p.update(kw)
    return p


add('BD_strength0', bend(strength=0))
for s in [45, 90, 180, -90, 360, 1139]:
    add('BD_s%g' % s, bend(strength=s, size=[2, 2, 2]))
add('BD_busy', bend(), radius=2, segments=24)
add('BD_busy_xf', bend(), radius=2, segments=24, mesh_xf=((-0.6, 3.9, 0), (0, 0, 0, 1), (1, 1, 1)))
for a in [45, 90, 180]:
    add('BD_angle%g' % a, bend(strength=90, size=[2, 2, 2], angle=a))
for size in [[2, 1, 2], [2, 4, 2], [1, 2, 3]]:
    add('BD_size_%s' % '_'.join(map(str, size)), bend(strength=90, size=size))
for origin in ['bottom', 'centerC', 'centerS', 'top']:
    add('BD_origin_%s' % origin, bend(strength=90, size=[2, 2, 2], origin=origin))
for mode in ['limited', 'unlimited', 'withinBox']:
    add('BD_mode_%s' % mode, bend(strength=90, size=[2, 1, 2], mode=mode))
for al in ['posY', 'negY', 'posX', 'negX', 'posZ', 'negZ']:
    add('BD_align_%s' % al, bend(strength=90, size=[2, 2, 2], alignment=al))
add('BD_keepLength_false', bend(strength=90, size=[2, 2, 2], keepLength=False))
add('BD_def_t', bend(strength=90, size=[2, 2, 2]), def_xf=((0, -0.5, 0), (0, 0, 0, 1), (1, 1, 1)))
add('BD_def_r', bend(strength=90, size=[2, 2, 2]), def_xf=((0, 0, 0), mk.quat_euler_deg(0, 0, 30), (1, 1, 1)))
add('BD_def_s', bend(strength=90, size=[2, 2, 2]), def_xf=((0, 0, 0), (0, 0, 0, 1), (2, 2, 2)))
add('BD_mesh_s', bend(strength=90, size=[2, 2, 2]), mesh_xf=((0, 0, 0), (0, 0, 0, 1), (2, 1, 1)))
add('BD_disabled', bend(strength=90, size=[2, 2, 2]))
m = json.load(open(lines[-1].split('|')[0]))
m['deformers'][0]['enabled'] = False
json.dump(m, open(lines[-1].split('|')[0], 'w'))
add('BD_align_auto', bend(strength=90, size=[2, 2, 2], alignment='auto'))
add('BD_centerC_unlimited', bend(strength=90, size=[2, 1, 2], origin='centerC', mode='unlimited'))
add('BD_centerS_limited_small', bend(strength=90, size=[2, 1, 2], origin='centerS'))
open(P + '/batch_bend.txt', 'w').write('\n'.join(lines) + '\n')
print(len(lines), 'bend probes')
