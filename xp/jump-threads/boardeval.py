import json, sys, statistics
r = json.load(open(sys.argv[1]))
st = []; th = []; bare = []; ps = []
for n, o in r.items():
    a, b = o['main'], o['switch']; p = (b['stitches'] - a['stitches']) / a['stitches'] * 100; ps.append(p)
    if p > 3: st.append((n, round(p, 1)))
    if b['thick'] is not None and a['thick'] is not None and b['thick'] - a['thick'] > a['wobble'] + 0.1: th.append((n, a['thick'], b['thick'], round(a['wobble'], 2), b['thick_all']))
    if b['bare'] - a['bare'] > 0.5: bare.append(n)
print(sys.argv[1], 'stitches >3%:', st, '| max', round(max(ps), 2), 'median', round(statistics.median(ps), 2))
print(' thickest up > wobble+0.1:', th); print(' bare up >0.5:', bare)
print(' threads to cut total change', sum(o['switch']['moves'] - o['main']['moves'] for o in r.values()))
