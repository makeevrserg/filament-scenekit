import json, copy, os, sys, uuid as _uuid

BASE = os.path.expanduser('~/Desktop/scenekit/reference/tride-projects/busy_6.1/proj/manifest.json')
PROBES = os.path.expanduser('~/Desktop/scenekit/reference/probes')

def _u(tag):
    return str(_uuid.uuid5(_uuid.NAMESPACE_URL, tag))

def base():
    m = json.load(open(BASE))
    m['id'] = _u('probe')
    m['scene']['stateMachines'] = [{"id": "main", "name": "Main", "states": [], "transitions": [], "initialStateId": "entry", "rules": [],
        "layers": [{"id": "probe_layer", "name": "probe_layer", "states": [{"id": "probe_state", "uuid": _u('probe_state'), "name": "S",
            "clipRef": "probe_tl", "speed": 1, "loopMode": "loop", "propertyValues": {}, "captureMeta": {"capturedAt": "", "nodeRefs": []}}],
            "transitions": [], "initialStateId": "probe_state", "weight": 1, "blendMode": "override", "rules": []}]}]
    m['timelines'] = [{"id": "probe_tl", "uuid": _u('probe_tl'), "name": "probe_tl", "fps": 30, "duration": 10, "loopMode": "loop", "keyedObjects": []}]
    m['materialOverrides'] = []
    m['lights'] = []
    m['bindings'] = []
    m['events'] = []
    m['bindingsGraph'] = {"nodes": {}}
    m['images'] = []
    m['textures'] = []
    m['generators'] = []
    m['effectors'] = []
    m['fields'] = []
    m['deformers'] = []
    m['datablocks'] = []
    m['nodes'] = []
    m['bakedClips'] = []
    m['meta'] = {}
    m['cameras'] = [{"id": "camera_1", "name": "CAM", "kind": "perspective", "yfov": 1.0, "znear": 0.1, "zfar": 1000}]
    m['activeCamera'] = 'camera_1'
    return m

def node(kind, name, uid=None, t=(0, 0, 0), r=(0, 0, 0, 1), s=(1, 1, 1), children=(), **extra):
    n = {"uid": uid or _u(name), "kind": kind, "translation": list(t), "rotation": list(r), "scale": list(s),
         "children": list(children), "visible": True, "name": name}
    n.update(extra)
    return n

def quat_euler_deg(x, y, z):
    import math
    cx, sx = math.cos(math.radians(x) / 2), math.sin(math.radians(x) / 2)
    cy, sy = math.cos(math.radians(y) / 2), math.sin(math.radians(y) / 2)
    cz, sz = math.cos(math.radians(z) / 2), math.sin(math.radians(z) / 2)
    # XYZ intrinsic (three.js order)
    return [sx * cy * cz + cx * sy * sz, cx * sy * cz - sx * cy * sz, cx * cy * sz + sx * sy * cz, cx * cy * cz - sx * sy * sz]

def sphere(name, radius=0.1):
    return {"uid": _u('db_' + name), "name": name, "primitives": [{"topology": "triangles", "attributes": [], "material": "material_10"}],
            "procedural": {"type": "sphere", "radius": radius, "segments": 4, "topology": "standard"}}

def effector(eid, params, fields=(), clamp=True, color=None, t=(0, 0, 0), r=(0, 0, 0, 1), s=(1, 1, 1)):
    e = {"id": eid, "uuid": _u('eff_' + eid), "name": eid, "params": params,
         "fields": [{"kind": "field", "node": f, "enabled": True, "opacity": 1, "blend": "normal", "value": True, "color": True, "direction": True} for f in fields],
         "clampFields": clamp, "color": color or {"mode": "off", "blending": "mix"}}
    return e, node('effector', eid, t=t, r=r, s=s, effector=eid)

def field(fid, shape, remap=None, clip=False, t=(0, 0, 0), r=(0, 0, 0, 1), s=(1, 1, 1)):
    rm = {"enabled": True, "strength": 1, "invert": False, "innerOffset": 0, "min": 0, "max": 1, "minMaxMode": "remap",
          "clampMin": False, "clampMax": False, "multiplier": 1, "contour": {"mode": "none"}}
    rm.update(remap or {})
    f = {"id": fid, "uuid": _u('fld_' + fid), "name": fid, "shape": shape, "remap": rm, "clipToShape": clip,
         "direction": {"invert": False, "length": "useValue", "scale": 1},
         "colorRemap": {"mode": "none", "color": [1, 1, 1], "gradient": {"interpolation": "smooth", "stops": [{"position": 0, "color": [0, 0, 0]}, {"position": 1, "color": [1, 1, 1]}]}}}
    return f, node('field', fid, t=t, r=r, s=s, field=fid)

def cloner_gen(gid, dist, sources, effectors=(), select='iterate', seed=0, extra=None):
    g = {"id": gid, "uuid": _u('gen_' + gid), "name": gid, "kind": "cloner", "premise": "F", "rules": "", "contextIgnore": "", "growth": 5,
         "values": {"angle": 25.7, "move": 0.12, "scale": 0.02, "tropism": 0.05, "randomness": 0, "seed": 1337, "moveMultiplier": 0.9,
                    "angleMultiplier": 1, "scaleMultiplier": 0.8, "growAngle": True, "growScale": True, "growMove": True},
         "curve": {"type": "catmull_rom", "subdivisions": 4, "tension": 0.5},
         "render": {"mode": "sweep", "radial": 6, "capEnds": True, "capStyle": "flat", "start": 0, "end": 1, "offset": 0},
         "cloner": {"sources": sources, "select": select, "distribution": dist,
                    "effectors": [{"type": "ref", "node": e, "enabled": True} for e in effectors], "seed": seed}}
    if extra: g.update(extra)
    return g

def scene(dist, effs=(), flds=(), n_sources=1, select='iterate', seed=0, cloner_t=(0, 0, 0), cloner_r=(0, 0, 0, 1), cloner_s=(1, 1, 1), radius=0.05, gen_extra=None,
          src_xf=None, src_db=None, source_order=None, extra_nodes=()):
    """effs: list of (effector_dict, node); flds: list of (field_dict, node); effector, field and extra nodes are top-level.
    src_xf: per source node (t, r, s); src_db: per source node datablock index; source_order: cloner.sources as source node indices."""
    m = base()
    src_db = list(src_db) if src_db is not None else list(range(n_sources))
    dbs = [sphere('src%d' % i, radius) for i in range(max(src_db) + 1)]
    m['datablocks'] = dbs
    src_nodes = []
    for i in range(n_sources):
        t, r, s = (src_xf[i] if src_xf else ((0, 0, 0), (0, 0, 0, 1), (1, 1, 1)))
        src_nodes.append(node('mesh', 'src%d' % i, t=t, r=r, s=s, datablock=dbs[src_db[i]]['uid']))
    nodes = []
    child_ids = list(range(1, 1 + n_sources))
    cl = node('cloner', 'cl', t=cloner_t, r=cloner_r, s=cloner_s, children=child_ids, generator='cl')
    nodes.append(cl)
    nodes += src_nodes
    cam = node('camera', 'CAM', t=(0, 0, 10), camera='camera_1')
    nodes.append(cam)
    for e, n in effs:
        m['effectors'].append(e); nodes.append(n)
    for f, n in flds:
        m['fields'].append(f); nodes.append(n)
    nodes += list(extra_nodes)
    order = source_order if source_order is not None else list(range(n_sources))
    g = cloner_gen('cl', dist, [src_nodes[i]['uid'] for i in order], [n['uid'] for e, n in effs], select, seed, gen_extra)
    m['generators'].append(g)
    m['nodes'] = nodes
    return m

def write(name, m, spec_extra=''):
    d = os.path.join(PROBES, 'in'); os.makedirs(d, exist_ok=True)
    p = os.path.join(d, name + '.json')
    json.dump(m, open(p, 'w'))
    return p
