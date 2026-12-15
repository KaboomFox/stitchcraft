"""Area of thread at 2 fills or more (and 2.5), from DST files, with letter-joins' raster (4 grids, mean):
python3 -I area2.py A B -> per changed text, A | B | C, medians. Writes area2-A-B.json."""
import json, sys, statistics as st
import numpy as np
sys.path.insert(0, '/home/claude/work/notes/letter-joins-work'); sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import causes as K, cut_sheets as CS
QL = '/home/claude/work/notes/quality-loop-work'
A, B = sys.argv[1], sys.argv[2]
a = json.load(open(f'corpus/{A}.json')); b = json.load(open(f'corpus/{B}.json')); crow = json.load(open(f'{QL}/corpus-look/c-rows.json'))
same = json.load(open(f'{QL}/corpus-look/c-same.json'))
changed = [i for i in range(len(a)) if a[i].get('hash') != b[i].get('hash')]
def meas(dst):
    seg = [q for q in CS.read(dst) if not q[4]]
    d = {'sewn': [[0, 0, 'Top', 'Top', q[0] / 10, q[1] / 10, q[2] / 10, q[3] / 10] for q in seg], 'origin': (0, 0)}
    r2 = r25 = mx = 0.0
    for shift in K.SHIFTS:
        cx, cy, kk, ll, keys, origin = K.raster(d, shift)
        x0, y0 = cx.min(), cy.min(); W, H = cx.max() - x0 + 2, cy.max() - y0 + 2
        per = np.zeros((W, H)); np.add.at(per, (cx - x0, cy - y0), ll)
        win = (per[:-1, :-1] + per[1:, :-1] + per[:-1, 1:] + per[1:, 1:]) * K.ROWS
        r2 += (win >= 2.0).sum() * K.CELL ** 2 / 4; r25 += (win >= 2.5).sum() * K.CELL ** 2 / 4; mx += win.max() / 4
    return dict(a2=round(r2, 3), a25=round(r25, 3), mx=round(mx, 3))
res = {}
for i in changed:
    res[i] = dict(A=meas(f'corpus/{A}/{i:04d}.dst'), B=meas(f'corpus/{B}/{i:04d}.dst'), C=meas(f'{QL}/corpus-look/c/{i:04d}.dst'), fam=crow[i]['fam'], same=same[str(i)] >= 0.6)
json.dump(res, open(f'area2-{A}-{B}.json', 'w'))
for name, ids in (('all changed', list(res)), ('same face', [i for i in res if res[i]['same']])):
    print(name, len(ids))
    for k in ('a2', 'a25', 'mx'):
        print(' ', k, ' | '.join(f"{w} {st.median(res[i][w][k] for i in ids):.3f}" for w in 'ABC'),
              f"B>A on {sum(1 for i in ids if res[i]['B'][k] > res[i]['A'][k])}, B<A on {sum(1 for i in ids if res[i]['B'][k] < res[i]['A'][k])}")
for f in sorted({res[i]['fam'] for i in res}):
    ids = [i for i in res if res[i]['fam'] == f]
    print(f, len(ids), 'a2', ' | '.join(f"{st.median(res[i][w]['a2'] for i in ids):.2f}" for w in 'ABC'), 'mx', ' | '.join(f"{st.median(res[i][w]['mx'] for i in ids):.2f}" for w in 'ABC'))
