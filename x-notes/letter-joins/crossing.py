"""Sewn stitches that cross bare cloth between parts: python3 -I crossing.py LABEL [KIND ...]. For each scored design
picture (placement 0), ours (LABEL) and C's: the moves sewn across bare cloth (a run of stitches whose needle points
lie on or near the drawing, crossing fabric farther than 0.3 mm from it) with the length of fabric crossed, the jump
threads of the file, and the threads to cut there would be if every such move crossing 1 mm of fabric or more were a
jump. Notes only."""
import json, os, sys
import numpy as np
from scipy import ndimage
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'logo-patch-work'))
import score_lp as S
import photos

label, kinds = sys.argv[1], sys.argv[2:] or ['logos', 'text']
SHOWS = 1.0      # fabric crossed, mm, from which a sewn move shows
OUT = 0.3        # how far off the drawing a point is on fabric, mm
tot = {'ours': [], 'C': []}
for kind in kinds:
    D = os.path.join(HERE, '..', 'quality-loop-work', 'sets', kind, f'design-{label}')
    S.HERE = D
    for m in json.load(open(f'{D}/set.json')):
        row = json.load(open(f"{D}/rows/{m['name']}.json"))
        lab, pal, cols = S.drawn(m)
        dist = ndimage.distance_transform_edt(lab < 0) / S.K
        H, W = lab.shape
        for who in ('main', 'C'):
            r = row[who]
            if 'shift' not in r: continue
            sx, sy = r['shift']
            def at(x, y):
                i, j = int(round((y + sy) * S.K)), int(round((x + sx) * S.K))
                return dist[i, j] if 0 <= i < H and 0 <= j < W else 99.0
            a = photos.decode(f"{D}/sewn/{m['name']}-{who}-0.dst")
            moves, cur, jumps = [], 0.0, 0
            for p, q in zip(a, a[1:]):
                if q[2]:
                    jumps += 1
                    if cur > 0: moves.append(cur); cur = 0.0
                    continue
                L = float(np.hypot(q[0] - p[0], q[1] - p[1])); n = max(2, int(L * S.K))
                ts = np.linspace(0, 1, n)
                off = [at(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t) > OUT for t in ts]
                bare = L * sum(off) / n
                if bare > 0.0 and at(q[0], q[1]) <= OUT and at(p[0], p[1]) <= OUT:
                    cur += bare
                elif cur > 0:
                    moves.append(cur); cur = 0.0
            if cur > 0: moves.append(cur)
            shows = [x for x in moves if x >= SHOWS]
            k = 'ours' if who == 'main' else 'C'
            tot[k].append(dict(name=m['name'], moves=len(moves), shows=len(shows), longest=max(moves, default=0.0),
                               sewn_mm=sum(shows), cut=r.get('moves'), cut_if=(r.get('moves') or 0) + len(shows)))
for k in ('ours', 'C'):
    R = tot[k]
    print(f"\n{k}: {len(R)} pictures. Moves sewn across fabric, median {np.median([r['moves'] for r in R]):.0f}; crossing {SHOWS} mm or more, "
          f"median {np.median([r['shows'] for r in R]):.0f}, all {sum(r['shows'] for r in R)}; fabric crossed by those, median "
          f"{np.median([r['sewn_mm'] for r in R]):.1f} mm; longest median {np.median([r['longest'] for r in R]):.1f} mm. Threads to cut median "
          f"{np.median([r['cut'] for r in R if r['cut'] is not None]):.0f}; if those were jumps {np.median([r['cut_if'] for r in R]):.0f}")
    lens = sorted(x for r in R for x in [r['longest']] if x > 0)
    for r in R: print('  ', r)
