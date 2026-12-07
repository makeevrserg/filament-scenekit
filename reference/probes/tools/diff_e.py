import json, math, os, sys
# usage:
#   python3 -I diff_e.py --all <ours_dir> <tride_dir> [prefix...]   one row per probe (worlds, bindings, states, events, changes, props)
#   python3 -I diff_e.py --show <tride_or_ours.json> [node...]       time series: needle translation.x per node, states, changed bindings
#   python3 -I diff_e.py <ours.json> <tride.json>                    per-sample detail of the first mismatches
TOL = 1e-3


def num(v):
    if isinstance(v, bool):
        return float(v)
    if isinstance(v, (int, float)):
        return float(v)
    return None


def value_err(a, b):
    if isinstance(a, list) or isinstance(b, list):
        a = a if isinstance(a, list) else [a]
        b = b if isinstance(b, list) else [b]
        if len(a) != len(b):
            n = min(len(a), len(b))
            return max([value_err(x, y) for x, y in zip(a[:n], b[:n])] + [0.0]) if n >= 3 else math.inf
        return max([value_err(x, y) for x, y in zip(a, b)] + [0.0])
    x, y = num(a), num(b)
    if x is None or y is None:
        return 0.0 if a == b else math.inf
    if isinstance(a, bool) != isinstance(b, bool) and isinstance(a, bool):
        return abs(x - y)
    return abs(x - y)


def skip_prop(k):
    return k.startswith('/node') or k.endswith('/geometry') or k.startswith('/deformed/')


def compare(ours, tride):
    res = {'worlds': 0.0, 'bindings': 0.0, 'states': 0, 'props': 0.0, 'notes': []}
    worst_b = None
    for so, st in zip(ours['samples'], tride['samples']):
        if len(so['worlds']) != len(st['worlds']):
            res['worlds'] = math.inf
        else:
            res['worlds'] = max([res['worlds']] + [abs(p - q) for p, q in zip(so['worlds'], st['worlds'])])
        for k, v in st.get('bindings', {}).items():
            if v is None:
                continue
            e = value_err(so.get('bindings', {}).get(k), v)
            if e > res['bindings']:
                res['bindings'], worst_b = e, (st['t'], k, so.get('bindings', {}).get(k), v)
        if so.get('states') != st.get('states'):
            res['states'] += 1
        mine = so.get('props', {})
        for k, v in st.get('props', {}).items():
            if skip_prop(k):
                continue
            if k in mine:
                scale = max([1.0] + [abs(x) for x in (v if isinstance(v, list) else [v]) if isinstance(x, (int, float))])
                res['props'] = max(res['props'], value_err(mine[k], v) / scale)
    if worst_b and res['bindings'] > TOL:
        res['notes'].append('binding %s at t=%g: ours %s tride %s' % (worst_b[1], worst_b[0], worst_b[2], worst_b[3]))
    ev = lambda d: [(e['tick'], e['name']) for e in d.get('events', [])]
    ch = lambda d: [(c['tick'], c['layer'], c['from'], c['to']) for c in d.get('changes', [])]
    res['events'] = ev(ours) == ev(tride)
    res['changes'] = ch(ours) == ch(tride)
    if not res['changes']:
        res['notes'].append('changes ours %s tride %s' % (ch(ours)[:4], ch(tride)[:4]))
    if not res['events']:
        res['notes'].append('events ours %s tride %s' % (ev(ours)[:4], ev(tride)[:4]))
    tk = set(k for s in tride['samples'] for k in s.get('props', {}) if not skip_prop(k))
    ok = set(k for s in ours['samples'] for k in s.get('props', {}))
    if tk - ok:
        res['notes'].append('tride-only props %s' % sorted(tk - ok)[:6])
    return res


def row(name, r):
    f = lambda x: '%.1e' % x if x != math.inf else 'inf'
    ok = r['worlds'] <= TOL and r['bindings'] <= TOL and r['states'] == 0 and r['events'] and r['changes'] and r['props'] <= TOL
    print('%-4s %-38s worlds %-8s bind %-8s states %-3d ev %-5s ch %-5s props %-8s %s' % (
        'OK' if ok else 'DIFF', name, f(r['worlds']), f(r['bindings']), r['states'], r['events'], r['changes'], f(r['props']), '; '.join(r['notes'])))
    return ok


def show(path, nodes):
    d = json.load(open(path))
    names = [n['name'] for n in d['nodes']]
    nodes = nodes or [0]
    print('layers', d.get('layers'))
    print('events', d.get('events'))
    print('changes', d.get('changes'))
    for diag in d.get('diagnostics', []):
        print('diagnostic', diag)
    prev = {}
    for s in d['samples']:
        xs = ' '.join('%9.5f' % s['worlds'][16 * i + 12] for i in nodes if 16 * i + 12 < len(s['worlds']))
        b = {k: v for k, v in s.get('bindings', {}).items() if prev.get(k) != v}
        prev = s.get('bindings', {})
        print('t=%-9g tick %-4s x[%s] %s states %s %s' % (s['t'], s.get('tick'), ','.join(names[i] for i in nodes), xs, s.get('states'), b or ''))


if sys.argv[1] == '--all':
    ours_dir, tride_dir = sys.argv[2], sys.argv[3]
    prefixes = tuple(sys.argv[4:])
    total = good = 0
    for name in sorted(os.listdir(tride_dir)):
        if not name.endswith('.json') or (prefixes and not name.startswith(prefixes)):
            continue
        mine = os.path.join(ours_dir, name)
        if not os.path.exists(mine):
            continue
        total += 1
        good += row(name[:-5], compare(json.load(open(mine)), json.load(open(os.path.join(tride_dir, name)))))
    print('%d of %d match' % (good, total))
elif sys.argv[1] == '--show':
    show(sys.argv[2], [int(x) for x in sys.argv[3:]])
else:
    ours, tride = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
    row(os.path.basename(sys.argv[2]), compare(ours, tride))
    shown = 0
    for so, st in zip(ours['samples'], tride['samples']):
        bad = [(i, a, b) for i, (a, b) in enumerate(zip(so['worlds'], st['worlds'])) if abs(a - b) > TOL]
        if bad and shown < 12:
            shown += 1
            print('t=%g node/elem %s' % (st['t'], [(i // 16, i % 16, round(a, 5), round(b, 5)) for i, a, b in bad[:6]]))
