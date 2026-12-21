"""Item 2: thread sewn on top of thread sewn before it. From plan dumps (SC_X_DUMP): each run of travel stitches
(role Travel, and a stitch sewn on from one element to the next with no jump) is looked at every 0.1 mm; a
point lies on top when a stitch sewn before the run lies there (0.4 mm thread) and none sewn after it does.
A run counts when more than 1 mm of it lies on top.
  python3 -I ontop.py dump  LABEL BIN SWITCH     (writes dumps/LABEL/NAME.csv)
  python3 -I ontop.py table LABEL...             (prints count / longest / sum per picture)"""
import csv, json, os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import sew as SEW
K = 10


def dump(label, binp, sw):
    env = dict(os.environ); env.pop('SC_X_JUMPS', None)
    if sw != '-': env['SC_X_JUMPS'] = sw
    out = f'{HERE}/dumps/{label}'; os.makedirs(out, exist_ok=True); M = SEW.metas()
    for r in csv.DictReader(open(SEW.G)):
        kind, m = M[r['set_name']]
        env['SC_X_DUMP'] = f"{out}/{m['name']}.csv"
        subprocess.run(SEW.args_for(binp, kind, m, f'{out}/tmp.pes'), capture_output=True, env=env, timeout=1800)
        print(r['number'], flush=True)


def measure(path):
    rows = list(csv.DictReader(open(path)))
    pts = np.array([[float(r['x']), float(r['y'])] for r in rows]); kind = [r['kind'] for r in rows]
    role = [r['role'] for r in rows]; el = [r['element'] for r in rows]; blk = [r['block'] for r in rows]
    sewn = [i for i in range(1, len(rows)) if kind[i] == 'Normal' and kind[i - 1] in ('Normal', 'Jump') and blk[i] == blk[i - 1]]
    sewn = [i for i in sewn if kind[i - 1] == 'Normal' or True]
    seg = [i for i in range(1, len(rows)) if kind[i] == 'Normal' and blk[i] == blk[i - 1] and kind[i - 1] != 'Stop']
    st = pts[[i for i in range(len(rows)) if kind[i] == 'Normal']]
    x0, y0 = st.min(0) - 2; W, H = (int(v) for v in (st.max(0) - (x0, y0) + 2) * K + 1)
    def img(order):
        im = Image.new('I', (W, H), -1); d = ImageDraw.Draw(im)
        for i in order:
            p, q = pts[i - 1], pts[i]
            if kind[i - 1] == 'Jump' and kind[i] == 'Normal' and np.allclose(p, q): continue
            if kind[i - 1] not in ('Normal',) and not np.allclose(p, q): continue  # a jump's landing is not a stitch
            d.line([((p[0] - x0) * K, (p[1] - y0) * K), ((q[0] - x0) * K, (q[1] - y0) * K)], fill=i, width=4)
        return np.array(im)
    last = img(seg); first = img(seg[::-1])
    travel = set(i for i in seg if role[i] == 'Travel' or (kind[i - 1] == 'Normal' and el[i] != el[i - 1] and role[i] != 'Lock' and role[i - 1] != 'Lock'))
    runs = []; cur = []
    for i in seg:
        if i in travel and (not cur or cur[-1] == i - 1): cur.append(i)
        elif i in travel: runs.append(cur); cur = [i]
        elif cur: runs.append(cur); cur = []
    if cur: runs.append(cur)
    out = []
    for r in runs:
        a, b = r[0], r[-1]; on = 0.0
        for i in r:
            p, q = pts[i - 1], pts[i]; L = float(np.hypot(*(q - p))); n = max(1, int(L / 0.1))
            for t in (np.arange(n) + 0.5) / n:
                x, y = int((p[0] + (q[0] - p[0]) * t - x0) * K), int((p[1] + (q[1] - p[1]) * t - y0) * K)
                if 0 <= x < W and 0 <= y < H and 0 <= first[y, x] < a and last[y, x] <= b: on += L / n
        if on > 1.0: out.append(round(on, 1))
    return out


def table(labels):
    names = [(r['number'], r['set_name']) for r in csv.DictReader(open(SEW.G))]
    res = {lab: {n: measure(f'{HERE}/dumps/{lab}/{name}.csv') for n, name in names if os.path.exists(f'{HERE}/dumps/{lab}/{name}.csv')} for lab in labels}
    json.dump(res, open(f'{HERE}/ontop-{"-".join(labels)}.json', 'w'))
    print('| # | ' + ' | '.join(f'{l}: runs on top > 1 mm / longest / sum' for l in labels) + ' |')
    for n, name in names:
        print(f'| {n} | ' + ' | '.join((lambda v: f'{len(v)} / {max(v, default=0):.1f} / {sum(v):.1f}')(res[l].get(n, [])) for l in labels) + ' |')


if __name__ == '__main__':
    if sys.argv[1] == 'dump': dump(*sys.argv[2:5])
    else: table(sys.argv[2:])
