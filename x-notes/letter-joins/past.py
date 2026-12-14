"""Which stitch reaches farthest past the drawn edge: python3 -I past.py LABEL KIND [names]. For each scored picture
(placement 0) the stitch whose thread lies farthest outside the painted drawing, how far, how long it is, and how far
its 2 needle points lie past the edge: a stitch whose ends both lie inside the drawing but crosses fabric is travel
between parts; a short one at an edge is a row end, a lock or a turn."""
import json, os, sys
import numpy as np
from scipy import ndimage
HERE = os.path.dirname(os.path.abspath(__file__))
LP = os.path.join(HERE, '..', 'logo-patch-work')
sys.path.insert(0, LP)
import score_lp as S
import photos

label, kind, want = sys.argv[1], sys.argv[2], sys.argv[3:]
D = os.path.join(HERE, '..', 'quality-loop-work', 'sets', kind, f'design-{label}')
S.HERE = D
K = S.K
out = []
for m in json.load(open(f'{D}/set.json')):
    if want and m['name'] not in want: continue
    row = json.load(open(f"{D}/rows/{m['name']}.json"))['main']
    if 'shift' not in row: continue
    lab, pal, cols = S.drawn(m)
    dist = ndimage.distance_transform_edt(lab < 0) / K
    a = photos.decode(f"{D}/sewn/{m['name']}-main-0.dst")
    sx, sy = row['shift']
    H, W = lab.shape
    def at(x, y):
        i, j = int(round((y + sy) * K)), int(round((x + sx) * K))
        return dist[i, j] if 0 <= i < H and 0 <= j < W else 99.0
    worst = (0.0, None)
    kinds = {'travel across fabric': 0.0, 'short (<1 mm) at an edge': 0.0, 'longer at an edge': 0.0}
    for p, q in zip(a, a[1:]):
        if q[2]: continue                                   # a jump: no thread on top
        L = float(np.hypot(q[0] - p[0], q[1] - p[1])); n = max(2, int(L * K * 2))
        far = max(at(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t) for t in np.linspace(0, 1, n))
        if far <= 0: continue
        ends = max(at(p[0], p[1]), at(q[0], q[1]))
        k = 'travel across fabric' if ends < 0.2 and far > 0.3 else 'short (<1 mm) at an edge' if L < 1 else 'longer at an edge'
        kinds[k] = max(kinds[k], far)
        if far > worst[0]: worst = (far, (round(L, 2), round(float(ends), 2), k, (round(float(p[0]), 1), round(float(p[1]), 1))))
    out.append((m['name'], round(worst[0], 2), worst[1], {k: round(v, 2) for k, v in kinds.items()}))
    print(out[-1], flush=True)
print('median of the farthest:', np.median([o[1] for o in out]))
for k in ('travel across fabric', 'short (<1 mm) at an edge', 'longer at an edge'):
    print(f'median farthest by {k}:', np.median([o[3][k] for o in out]))
