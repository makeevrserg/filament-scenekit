import json, math, os, sys
# usage: python3 -I scene_report.py <ours/S_x.json> <out/S_x.json> <manifest.json>
# one row per generator: instance counts, noise drivers (random/curl effectors, random fields), and pooled statistics
ours, tride, manifest = (json.load(open(p)) for p in sys.argv[1:4])
nodes = {n['uid']: n for n in manifest['nodes']}
effectors = {e['id']: e for e in manifest['effectors']}
fields = {f['id']: f for f in manifest['fields']}


def drivers(gen):
    out = []
    for ref in gen['cloner']['effectors']:
        if not ref.get('enabled', True):
            continue
        e = effectors.get(nodes.get(ref['node'], {}).get('effector'))
        if not e:
            continue
        kind = e['params']['type']
        if kind in ('random', 'curl'):
            out.append(kind)
        for fr in e['fields']:
            f = fields.get(nodes.get(fr['node'], {}).get('field'))
            if fr.get('enabled', True) and f and f['shape']['type'] == 'random':
                out.append('%s+randomField' % kind)
    if gen['cloner'].get('select') == 'random' and len(set(gen['cloner']['sources'])) > 1:
        out.append('randomSelect')
    return sorted(set(out))


def pooled(sample, gid):
    return [v['m'][16 * k:16 * k + 16] for v in sample['instances'].get(gid, {}).values() for k in range(len(v['m']) // 16)]


def stats(ms):
    if not ms:
        return 'empty'
    n = len(ms)
    c = [sum(m[12 + k] for m in ms) / n for k in range(3)]
    sd = [math.sqrt(sum((m[12 + k] - c[k]) ** 2 for m in ms) / n) for k in range(3)]
    sc = sum(sum(math.sqrt(sum(m[4 * j + i] ** 2 for i in range(3))) for j in range(3)) / 3 for m in ms) / n
    return 'centre (%.2f %.2f %.2f) sd (%.2f %.2f %.2f) scale %.3f' % (*c, *sd, sc)


def max_err(a, b):
    if len(a) != len(b):
        return math.inf
    key = lambda m: tuple(round(x, 3) for x in m[12:15] + m[0:11])
    a, b = sorted(a, key=key), sorted(b, key=key)
    return max((abs(x - y) for p, q in zip(a, b) for x, y in zip(p, q)), default=0.0)


gens = {g['id']: g for g in manifest['generators'] if g.get('cloner')}
for so, st in zip(ours['samples'], tride['samples']):
    print('t=%g' % st['t'])
    for gid in st['instances']:
        a, b = pooled(so, gid), pooled(st, gid)
        d = drivers(gens[gid]) if gid in gens else ['not a cloner']
        print('  %-26s n %5d/%-5d err %-8s by %s' % (gid, len(a), len(b), '%.2e' % max_err(a, b), ','.join(d) or 'deterministic'))
        print('      ours  %s\n      tride %s' % (stats(a), stats(b)))
