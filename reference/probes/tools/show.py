import json, sys
# usage: python3 -I show.py out/<probe>.json [sampleIndex]  -> per module: index, translation, diag of 3x3 scale, colour
d = json.load(open(sys.argv[1])); si = int(sys.argv[2]) if len(sys.argv) > 2 else 0
s = d['samples'][si]
for gid, mods in s['instances'].items():
    for sym, v in mods.items():
        m = v['m']; c = v['c']
        print('module', sym[:8], len(m) // 16, 'instances')
        for i in range(len(m) // 16):
            a = m[16*i:16*i+16]
            print(i, 't=(%.4f,%.4f,%.4f)' % (a[12], a[13], a[14]), 'col0=(%.4f,%.4f,%.4f) col1=(%.4f,%.4f,%.4f) col2=(%.4f,%.4f,%.4f)' % tuple(a[0:3] + a[4:7] + a[8:11]), 'c=', c[4*i:4*i+4])
