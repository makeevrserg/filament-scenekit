import json, os, sys
# usage: python3 -I diff_bend.py <ours_dir> <tride_dir>   max vertex error of every deformed mesh per BD_ probe
ours_dir, tride_dir = sys.argv[1], sys.argv[2]
for name in sorted(os.listdir(tride_dir)):
    if not name.startswith('BD_') or not os.path.exists(os.path.join(ours_dir, name)):
        continue
    t = json.load(open(os.path.join(tride_dir, name)))
    o = json.load(open(os.path.join(ours_dir, name)))
    td, od = t['samples'][0].get('deformed', {}), o['samples'][0].get('deformed', {})
    if not td:
        print('%-28s tride: no deformed mesh; ours: %d' % (name[:-5], len(od)))
        continue
    err = max(max(abs(a - b) for a, b in zip(od.get(k, []), v)) if len(od.get(k, [])) == len(v) else float('inf') for k, v in td.items())
    print('%-4s %-28s max vertex error %.2e' % ('OK' if err < 1e-3 else 'DIFF', name[:-5], err))
