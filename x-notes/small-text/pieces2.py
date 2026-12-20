"""Does a switch lose a piece, or leave a run untied? And (pieces2) the cloth main covers that it leaves bare, from the plan
dumps (design coordinates, so a moved start does not shift the picture): stitches 0.4 mm wide at 20 px/mm.
Does a switch lose a piece, or leave a run untied? python3 -I pieces.py BIN LABEL [VAR=VALUE...] over the corpus.
From the plan dump: the elements that sew any stitch, and for every run (a stitch not starting where the one before
ended starts a new run) whether it starts and ends with a lock. Compared with bin/stitch-main's dump. Writes pieces-LABEL.json."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from PIL import Image, ImageDraw
P = 20
CORPUS = '/root/.cache/stitchcraft/corpus'
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
binp, label = sys.argv[1], sys.argv[2]; env_extra = dict(kv.split('=', 1) for kv in sys.argv[3:])
od = f'{HERE}/out/pieces2-{label}'; os.makedirs(od, exist_ok=True)


def read(b, i, env):
    m = rows[i]; dump = f'{od}/{i:04d}-{b}.json'
    subprocess.run([binp if b == 'x' else f'{HERE}/bin/stitch-main', 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', f'{od}/{i:04d}-{b}.dst'],
                   env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env), capture_output=True)
    d = json.load(open(dump)); os.remove(dump); os.remove(f'{od}/{i:04d}-{b}.dst')
    s = d['sewn']; runs = []; cur = []
    for k, q in enumerate(s):
        if k and (q[4], q[5]) != (s[k - 1][6], s[k - 1][7]):
            runs.append(cur); cur = []
        cur.append(q)
    if cur: runs.append(cur)
    untied = sum(1 for r in runs if r[0][2] != 'Lock' or r[-1][2] != 'Lock')
    count = {}
    for q in s:
        if q[2] not in ('Lock', 'Travel', 'Jump'): count[q[1]] = count.get(q[1], 0) + 1
    segs = [(q[4], q[5], q[6], q[7]) for q in s if q[2] != 'Jump']
    return dict(elements=sorted(count), runs=len(runs), untied=untied, roles=sorted({q[2] for q in s}), segs=segs)


def one(i):
    a, b = read('m', i, {}), read('x', i, env_extra)
    xs = [v for q in a['segs'] + b['segs'] for v in (q[0], q[2])]; ys = [v for q in a['segs'] + b['segs'] for v in (q[1], q[3])]
    x0, y0 = min(xs) - 0.5, min(ys) - 0.5; W = int((max(xs) - x0 + 0.5) * P) + 2; H = int((max(ys) - y0 + 0.5) * P) + 2
    def cover(segs):
        im = Image.new('1', (W, H)); d = ImageDraw.Draw(im)
        for q in segs: d.line([((q[0] - x0) * P, (q[1] - y0) * P), ((q[2] - x0) * P, (q[3] - y0) * P)], fill=1, width=int(0.4 * P))
        return np.array(im)
    ca, cb = cover(a['segs']), cover(b['segs'])
    bare = float((ca & ~cb).sum()) / P / P; new = float((cb & ~ca).sum()) / P / P; frac = float((ca & ~cb).sum()) / max(1, int(ca.sum()))
    return dict(i=i, bare=bare, new=new, frac=frac, lost=[e for e in a['elements'] if e not in b['elements']], untied_main=a['untied'], untied=b['untied'], runs_main=a['runs'], runs=b['runs'], roles=b['roles'])


with ThreadPoolExecutor(2) as ex:
    res = list(ex.map(one, range(len(rows))))
json.dump(res, open(f'{HERE}/pieces2-{label}.json', 'w'))
import statistics as st
for hs in ((4, 5), (4, 5, 6, 7, 8)):
    sel = [r for r in res if rows[r['i']]['h'] in hs]
    print(label, f'bare cloth at {hs} mm, {len(sel)} texts: median {st.median(r["bare"] for r in sel):.3f} mm2, {st.median(r["frac"] for r in sel) * 100:.2f} % of what main covers; max {max(r["bare"] for r in sel):.2f} mm2 ({max(r["frac"] for r in sel) * 100:.1f} %), newly covered median {st.median(r["new"] for r in sel):.3f}')
worst = sorted(res, key=lambda r: -r['frac'])[:5]
print(label, 'most left bare:', [(r['i'], round(r['bare'], 2), round(r['frac'] * 100, 1)) for r in worst])
print(label, 'texts losing a piece:', [(r['i'], r['lost']) for r in res if r['lost']])
print(label, 'runs not tied at both ends: main', sum(r['untied_main'] for r in res), 'switch', sum(r['untied'] for r in res), 'texts', [r['i'] for r in res if r['untied'] > r['untied_main']][:20])
print(label, 'runs total main', sum(r['runs_main'] for r in res), 'switch', sum(r['runs'] for r in res), 'roles seen', sorted({x for r in res for x in r['roles']}))
