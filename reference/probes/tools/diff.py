import json, math, os, sys
# usage:
#   python3 -I diff.py <ours.json> <tride.json> [manifest.json]   per-module errors (or statistics for stochastic probes)
#   python3 -I diff.py --all <ours_dir> <tride_dir> [prefix...]     one row per probe present in both directories
PROBES = os.path.expanduser('~/Desktop/scenekit/reference/probes')
TOL = 1e-3
STOCHASTIC = ('E_', 'F_', 'C_random_random', 'C_noise', 'A_select_random')


def mats(flat):
    return [flat[16 * i:16 * i + 16] for i in range(len(flat) // 16)]


def norm3(c):
    return math.sqrt(c[0] * c[0] + c[1] * c[1] + c[2] * c[2])


def decompose(m):
    cols = [m[0:3], m[4:7], m[8:11]]
    scales = [norm3(c) for c in cols]
    rot = [[v / s if s > 1e-9 else 0.0 for v in c] for c, s in zip(cols, scales)]
    return m[12:15], rot, scales


def module_errors(a, b):
    pe = re = se = 0.0
    for x, y in zip(mats(a), mats(b)):
        tx, rx, sx = decompose(x)
        ty, ry, sy = decompose(y)
        pe = max(pe, max(abs(p - q) for p, q in zip(tx, ty)))
        se = max(se, max(abs(p - q) for p, q in zip(sx, sy)))
        if min(sx) > 1e-6 and min(sy) > 1e-6:
            re = max(re, max(abs(p - q) for cx, cy in zip(rx, ry) for p, q in zip(cx, cy)))
    return pe, re, se


def exact(ours, tride):
    rows, worst = [], 0.0
    for so, st in zip(ours['samples'], tride['samples']):
        we = max((abs(p - q) for p, q in zip(so['worlds'], st['worlds'])), default=0.0)
        if len(so['worlds']) != len(st['worlds']):
            we = float('inf')
        worst = max(worst, we)
        rows.append(('t=%g' % st['t'], 'worlds', we, 0.0, 0.0, ''))
        for gid, mods in st['instances'].items():
            mine_mods = so['instances'].get(gid, {})
            same_counts = all(len(mine_mods.get(sym, {}).get('m', [])) == len(v['m']) for sym, v in mods.items())
            if not same_counts:
                a = pooled(mine_mods)
                b = pooled(mods)
                label = '%s (pooled)' % gid
                if len(a) != len(b):
                    rows.append(('t=%g' % st['t'], label, math.inf, math.inf, math.inf, 'count %d vs %d' % (len(a) // 16, len(b) // 16)))
                    worst = math.inf
                    continue
                pe, _, _ = module_errors(a, b)
                _, re, se = module_errors(pooled(mine_mods, linear=True), pooled(mods, linear=True))
                worst = max(worst, pe, re, se)
                rows.append(('t=%g' % st['t'], label, pe, re, se, 'module split differs (random select); rot/scale compared as sorted sets'))
                continue
            for sym, v in mods.items():
                mine = mine_mods.get(sym, {'m': []})
                pe, re, se = module_errors(mine['m'], v['m'])
                worst = max(worst, pe, re, se)
                rows.append(('t=%g' % st['t'], '%s/%s' % (gid, sym[:8]), pe, re, se, ''))
    return worst, rows


def pooled(mods, linear=False):
    all_mats = [m for v in mods.values() for m in mats(v['m'])]
    all_mats.sort(key=lambda m: tuple(round(x, 3) for x in (m[0:11] if linear else m[12:15] + m[0:11])))
    return [x for m in all_mats for x in m]


def rest_positions(manifest_path):
    m = json.load(open(manifest_path))
    d = m['generators'][0]['cloner']['distribution']
    if d.get('mode') != 'grid':
        return None
    (cx, cy, cz), size = d['count'], d['size']
    ax = lambda i, c, s: 0.0 if c <= 1 else i * s / (c - 1) - s / 2
    return [(ax(x, cx, size[0]), ax(y, cy, size[1]), ax(z, cz, size[2])) for z in range(cz) for y in range(cy) for x in range(cx)]


def stats_of(sample, rest):
    flat = [mat for mods in sample['instances'].values() for v in mods.values() for mat in mats(v['m'])]
    counts = [len(v['m']) // 16 for mods in sample['instances'].values() for v in mods.values()]
    alive = [m for m in flat if min(decompose(m)[2]) > 1e-6]
    out = {'n': len(flat), 'alive': len(alive), 'modules': counts}
    scales = [sum(decompose(m)[2]) / 3 for m in alive]
    out['scale'] = mean_sd(scales)
    angles = [math.degrees(math.acos(max(-1.0, min(1.0, (sum(decompose(m)[1][i][i] for i in range(3)) - 1) / 2)))) for m in alive]
    out['angle'] = mean_sd(angles)
    if rest and len(rest) == len(flat) and len(counts) == 1:
        disp = [[m[12 + k] - r[k] for k in range(3)] for m, r in zip(flat, rest) if min(decompose(m)[2]) > 1e-6]
        out['disp'] = mean_sd([norm3(d) for d in disp])
        out['dxyz_sd'] = [mean_sd([d[k] for d in disp])[1] for k in range(3)]
    return out


def mean_sd(xs):
    if not xs:
        return (0.0, 0.0)
    mu = sum(xs) / len(xs)
    return (mu, math.sqrt(sum((x - mu) ** 2 for x in xs) / len(xs)))


def rel(a, b):
    return abs(a - b) / max(abs(b), 1e-3)


def stochastic(ours, tride, manifest):
    rest = rest_positions(manifest) if manifest and os.path.exists(manifest) else None
    rows, worst = [], 0.0
    for so, st in zip(ours['samples'], tride['samples']):
        a, b = stats_of(so, rest), stats_of(st, rest)
        errs = [rel(a['alive'], b['alive']) if b['n'] else 0.0, rel(a['scale'][0], b['scale'][0])]
        if 'disp' in b:
            errs += [rel(a['disp'][0], b['disp'][0]), rel(a['disp'][1], b['disp'][1])]
        if len(b['modules']) > 1:
            errs += [rel(x, y) for x, y in zip(a['modules'], b['modules'])]
        e = max(errs)
        worst = max(worst, e)
        rows.append((st['t'], a, b, e))
    return worst, rows


def fmt_stats(s):
    parts = ['alive %d/%d' % (s['alive'], s['n']), 'scale %.3f±%.3f' % s['scale'], 'angle %.1f±%.1f' % s['angle']]
    if 'disp' in s:
        parts.append('disp %.3f±%.3f sd(xyz) %s' % (s['disp'] + ('/'.join('%.3f' % v for v in s['dxyz_sd']),)))
    if len(s['modules']) > 1:
        parts.append('modules %s' % s['modules'])
    return ' '.join(parts)


def compare(ours_path, tride_path, manifest=None, verbose=True):
    ours, tride = json.load(open(ours_path)), json.load(open(tride_path))
    name = os.path.splitext(os.path.basename(tride_path))[0]
    if name.startswith(STOCHASTIC):
        worst, rows = stochastic(ours, tride, manifest)
        if verbose:
            for t, a, b, e in rows:
                print('t=%-6g rel %.3f\n   ours  %s\n   tride %s' % (t, e, fmt_stats(a), fmt_stats(b)))
        return 'stats', worst
    worst, rows = exact(ours, tride)
    if verbose:
        for t, what, pe, re, se, note in rows:
            print('%-7s %-20s pos %.2e rot %.2e scale %.2e %s' % (t, what, pe, re, se, note))
    return 'exact', worst


def main():
    if sys.argv[1] == '--all':
        ours_dir, tride_dir, prefixes = sys.argv[2], sys.argv[3], tuple(sys.argv[4:]) or ('',)
        names = sorted(f for f in os.listdir(tride_dir) if f.endswith('.json') and f.startswith(prefixes)
                       and (f.startswith('S_') or os.path.exists(os.path.join(PROBES, 'in', f))))
        ok = total = 0
        for f in names:
            ours_path = os.path.join(ours_dir, f)
            if not os.path.exists(ours_path):
                print('%-40s MISSING (ours)' % f[:-5])
                continue
            manifest = os.path.join(PROBES, 'in', f)
            kind, worst = compare(ours_path, os.path.join(tride_dir, f), manifest, verbose=False)
            good = worst <= (TOL if kind == 'exact' else 0.2)
            ok += good
            total += 1
            print('%-40s %-5s %-9s %s' % (f[:-5], kind, '%.2e' % worst, 'OK' if good else 'DIFF'))
        print('%d/%d within tolerance (exact %.0e, stats rel 0.2)' % (ok, total, TOL))
    else:
        manifest = sys.argv[3] if len(sys.argv) > 3 else os.path.join(PROBES, 'in', os.path.basename(sys.argv[2]))
        compare(sys.argv[1], sys.argv[2], manifest)


main()
