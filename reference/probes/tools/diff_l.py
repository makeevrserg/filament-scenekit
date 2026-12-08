import json, math, os, sys

TOL = 1e-3


def load(p):
    try:
        return json.load(open(p))
    except Exception:
        return None


def maxdiff(a, b):
    if len(a) != len(b):
        return None
    return max((abs(x - y) for x, y in zip(a, b)), default=0.0)


def frames_cmp(fa, fb):
    if len(fa) != len(fb):
        return 'frames %d vs %d' % (len(fa), len(fb))
    worst = 0.0
    for a, b in zip(fa, fb):
        if a['s'] != b['s'] or a['b'] != b['b']:
            return 'frame symbol/birth %s%s vs %s%s' % (a['s'], a['b'], b['s'], b['b'])
        for k in ('p', 'h', 'l', 'u'):
            worst = max(worst, maxdiff(a[k], b[k]))
        worst = max(worst, abs(a['sc'] - b['sc']))
    return None if worst < TOL else 'frames max %.4g' % worst


def geo_cmp(ga, gb):
    if ga is None or gb is None:
        return None if ga is None and gb is None else 'geometry missing'
    if ga['topology'] != gb['topology']:
        return 'topology %s vs %s' % (ga['topology'], gb['topology'])
    na, nb = len(ga['positions']) // 3, len(gb['positions']) // 3
    if na != nb:
        return 'verts %d vs %d (idx %d vs %d)' % (na, nb, len(ga['indices']), len(gb['indices']))
    out = []
    if ga['indices'] != gb['indices']:
        out.append('indices differ')
    for k in ('positions', 'normals', 'uvs'):
        d = maxdiff(ga[k], gb[k])
        if d is None:
            out.append('%s len %d vs %d' % (k, len(ga[k]), len(gb[k])))
        elif d >= TOL:
            out.append('%s max %.4g' % (k, d))
    return '; '.join(out) or None


def inst_cmp(ia, ib):
    out = []
    for gid, mods in ib.items():
        for sym, v in mods.items():
            a = ia.get(gid, {}).get(sym)
            if a is None:
                if v['m']:
                    out.append('%s/%s missing' % (gid, sym[:8]))
                continue
            d = maxdiff(a['m'], v['m'])
            if d is None:
                out.append('%s/%s count %d vs %d' % (gid, sym[:8], len(a['m']) // 16, len(v['m']) // 16))
            elif d >= TOL:
                out.append('%s/%s max %.4g' % (gid, sym[:8], d))
    return '; '.join(out) or None


def compare(ours, tride):
    a, b = load(ours), load(tride)
    if a is None or b is None:
        return 'missing ' + ('ours' if a is None else 'tride')
    res = []
    for sa, sb in zip(a['samples'], b['samples']):
        la = sa.get('lsystems', {}).get('ls')
        lb = sb.get('lsystems', {}).get('ls')
        if lb is not None:
            if la is None:
                res.append('t=%g no lsystem' % sb['t'])
                continue
            for name, r in (('frames', frames_cmp(la['frames'], lb['frames'])), ('geo', geo_cmp(la.get('geometry'), lb.get('geometry')))):
                if r:
                    res.append('t=%g %s' % (sb['t'], r))
            fa, fb = la.get('flow'), lb.get('flow')
            if (fa is None) != (fb is None):
                res.append('t=%g flow presence' % sb['t'])
            elif fb is not None and fa['count'] != fb['count']:
                res.append('t=%g flow count %d vs %d' % (sb['t'], fa['count'], fb['count']))
        r = inst_cmp(sa.get('instances', {}), sb.get('instances', {}))
        if r:
            res.append('t=%g inst %s' % (sb['t'], r))
    return '; '.join(res[:4]) or 'OK'


if __name__ == '__main__':
    ours_dir, tride_dir = sys.argv[1], sys.argv[2]
    prefixes = sys.argv[3:] or ['L_']
    names = sorted(n[:-5] for n in os.listdir(tride_dir) if n.endswith('.json') and any(n.startswith(p) for p in prefixes))
    ok = 0
    for n in names:
        r = compare(os.path.join(ours_dir, n + '.json'), os.path.join(tride_dir, n + '.json'))
        ok += r == 'OK'
        print('%-40s %s' % (n, r))
    print('%d/%d OK' % (ok, len(names)))
