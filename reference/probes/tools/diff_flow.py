import glob, json, os, sys

TOL = 1e-3


def load(p):
    try:
        return json.load(open(p))
    except Exception:
        return None


def geometries(doc):
    for s in (doc or {}).get('samples', []):
        for key, system in (s.get('lsystems') or {}).items():
            g = system.get('geometry')
            if g and g.get('flow'):
                yield s['t'], key, g


def compare(ga, gb):
    fa, fb = ga.get('flow') or [], gb.get('flow') or []
    if len(fa) != len(fb):
        return 'flow len %d vs %d' % (len(fa), len(fb)), None
    if ga['positions'] != gb['positions'] and len(ga['positions']) != len(gb['positions']):
        return 'geometry differs', None
    worst = [0.0, 0.0, 0.0]
    bad = 0
    for i in range(0, len(fa), 4):
        row = [abs(fa[i + k] - fb[i + k]) for k in range(3)]
        for k in range(3):
            worst[k] = max(worst[k], row[k])
        if max(row) >= TOL:
            bad += 1
    return None, (bad, len(fa) // 4, worst)


def main():
    ours, oracle = sys.argv[1], sys.argv[2]
    prefixes = sys.argv[3:]
    files = sorted(glob.glob(os.path.join(oracle, '*.json')))
    exact = near = off = 0
    for f in files:
        name = os.path.basename(f)
        if prefixes and not any(name.startswith(p) for p in prefixes):
            continue
        theirs = load(f)
        mine = load(os.path.join(ours, name))
        if not list(geometries(theirs)):
            continue
        if mine is None:
            print('MISSING', name)
            off += 1
            continue
        mg = {(t, k): g for t, k, g in geometries(mine)}
        for t, k, g in geometries(theirs):
            other = mg.get((t, k))
            if other is None:
                print('NOFLOW', name, t, k)
                off += 1
                continue
            err, stats = compare(other, g)
            if err:
                print('DIFF  ', name, err)
                off += 1
            else:
                bad, total, worst = stats
                if bad == 0:
                    exact += 1
                else:
                    off += 1
                    print('DIFF  ', name, 'vertices off %d/%d' % (bad, total), 'max xyz %.4g %.4g %.4g' % tuple(worst))
    print('flow match %d, differ %d' % (exact, off))


main()
