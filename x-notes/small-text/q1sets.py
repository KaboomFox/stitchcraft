"""Round 4, question 1: what makes each design logo's and patch's thickest spot (never `unseen`).

python3 -I q1sets.py BIN LABEL [--env K=V] [--c] [names...]
Ours: `BIN plan svg --auto` with SC_X_DUMP_PLAN; the engine's thickness measure replayed per element and role
(letter-joins-work/causes.py raster, 4 grids 0.25 mm apart, the grid with the most), and the thread of that window
split by what made it: an element's top by its kind (a piece sewn as rows or a fill or satin, of drawn lettering or
not, the border of a patch), travel, locks, underlay. Lettering: an element whose top stitches lie on the set's text
mask (mask/NAME.svg) for half or more of their points, the sewn picture laid on the drawing by its box's centre.
With --c, C's file (design-st-main/sewn/NAME-C-0.dst, the same file in every label) is read the same way as far as a
stitch file allows: a run between jumps by its colour block, its shape (satin, fill, run by the share of stitches
that turn back), on lettering or not, and its short end stitches (lock-like) and its long cross stitches (travel).
Rows: out/q1s-LABEL/NAME.json; a table on stdout.
"""
import json, math, os, subprocess, sys
import numpy as np
from PIL import Image
from scipy import ndimage
sys.path.insert(0, '/home/claude/work/notes/letter-joins-work')
sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import causes as K
import cut_sheets as CS

HERE = os.path.dirname(os.path.abspath(__file__))
QL = '/home/claude/work/notes/quality-loop-work/sets'
PX = 8


def pictures(want):
    for kind in ('logos', 'patches'):
        for m in json.load(open(f'{QL}/{kind}/design/set.json')):
            if not want or m['name'] in want:
                yield kind, m


def drawing(kind, m):
    """The drawing's painted box centre (mm) and the text mask, dilated by 0.3 mm (pull compensation)."""
    a = np.array(Image.open(f"{QL}/{kind}/design/png/{m['name']}-8.png").convert('RGBA'))
    ys, xs = np.nonzero(a[:, :, 3] > 128)
    centre = ((xs.min() + xs.max() + 1) / 2 / PX, (ys.min() + ys.max() + 1) / 2 / PX)
    t = np.array(Image.open(f"{QL}/{kind}/design/png-mask/{m['name']}-8.png").convert('RGBA'))
    mask = (t[:, :, 3] > 200) & (t[:, :, 0] >= 1) & (t[:, :, 0] <= len(m['texts']))
    mask = ndimage.binary_dilation(mask, iterations=round(0.3 * PX))
    return centre, mask


def on_mask(mask, pts):
    pts = np.asarray(pts)
    if len(pts) == 0: return 0.0
    x = np.clip((pts[:, 0] * PX).astype(int), 0, mask.shape[1] - 1); y = np.clip((pts[:, 1] * PX).astype(int), 0, mask.shape[0] - 1)
    return float(mask[y, x].mean())


def window(segs_keys, nkeys):
    """segs_keys: list of (x0, y0, x1, y1, key). The window of most thread over 4 grids: (fills, per key, centre)."""
    best = None
    for shift in K.SHIFTS:
        cx, cy, kk, ll = [], [], [], []
        minx = min(min(s[0], s[2]) for s in segs_keys); miny = min(min(s[1], s[3]) for s in segs_keys)
        for x0, y0, x1, y1, k in segs_keys:
            L = math.hypot(x1 - x0, y1 - y0)
            if L <= 0: continue
            n = max(1, math.ceil(L / K.CELL)); nx, ny = -(y1 - y0) / L * K.THREAD / 4, (x1 - x0) / L * K.THREAD / 4
            for i in range(n):
                t = (i + 0.5) / n; mx, my = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
                for sg in (1, -1):
                    cx.append(math.floor((mx + sg * nx - minx + shift[0]) / K.CELL) + 1); cy.append(math.floor((my + sg * ny - miny + shift[1]) / K.CELL) + 1)
                    kk.append(k); ll.append(L / n / 2)
        cx, cy, kk, ll = map(np.array, (cx, cy, kk, ll))
        x0, y0 = cx.min(), cy.min(); W, H = cx.max() - x0 + 2, cy.max() - y0 + 2
        per = np.zeros((nkeys, W, H)); np.add.at(per, (kk, cx - x0, cy - y0), ll)
        win = (per[:, :-1, :-1] + per[:, 1:, :-1] + per[:, :-1, 1:] + per[:, 1:, 1:]) * K.ROWS
        tot = win.sum(0); i, j = np.unravel_index(np.argmax(tot), tot.shape)
        at = (minx - K.CELL + (i + x0 + 1) * K.CELL - shift[0], miny - K.CELL + (j + y0 + 1) * K.CELL - shift[1])
        if best is None or tot[i, j] > best[0]: best = (float(tot[i, j]), win[:, i, j].copy(), at)
    return best


def fam_of_stitch(st):
    st = st or ''
    return 'satin' if 'Satin' in st else 'fill' if ('Tatami' in st or 'Fill' in st) else 'run'


def ours(binp, label, kind, m, env):
    od = f'{HERE}/out/q1s-{label}'; os.makedirs(od, exist_ok=True)
    dump, pes = f"{od}/{m['name']}.dump.json", f"{od}/{m['name']}.pes"
    r = subprocess.run([binp, 'plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto', '-o', pes],
                       env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env), capture_output=True, text=True)
    if r.returncode != 0: return {'error': r.stderr[-300:]}
    d = json.load(open(dump))
    centre, mask = drawing(kind, m)
    sewn = d['sewn']
    xs = [v for s in sewn for v in (s[4], s[6])]; ys = [v for s in sewn for v in (s[5], s[7])]
    off = (centre[0] - (min(xs) + max(xs)) / 2, centre[1] - (min(ys) + max(ys)) / 2)
    tops = {}
    for s in sewn:
        if s[2] == 'Top' and s[1] is not None: tops.setdefault(s[1], []).append((s[6] + off[0], s[7] + off[1]))
    border = (m.get('border') or '').lower()
    cat = {}
    for el, pts in tops.items():
        eid = d['elements'][el]; k = d['kinds'].get(eid) or {}
        text = on_mask(mask, pts) >= 0.5
        where = 'lettering' if text else ('border' if border and (k.get('thread') or '').lower() == border else 'drawing')
        cat[el] = (f"{'rows piece' if k.get('rows') else fam_of_stitch(k.get('stitch'))} of {where}", eid)
    keys, kix, segs = [], {}, []
    for s in sewn:
        role = s[2]
        if role == 'Top': key = cat.get(s[1], ('?', None))[0] + ' #' + str(s[1])
        else: key = role.lower()
        if key not in kix: kix[key] = len(keys); keys.append(key)
        segs.append((s[4], s[5], s[6], s[7], kix[key]))
    most, f, at = window(segs, len(keys))
    split = {}
    for key, v in zip(keys, f):
        if v > 1e-3: split[key] = round(float(v), 3)
    by_cat = {}
    for key, v in split.items():
        c = key.split(' #')[0]; by_cat[c] = round(by_cat.get(c, 0) + v, 3)
    els = sorted(((v, key) for key, v in split.items() if ' #' in key), reverse=True)
    spot = (at[0] + off[0], at[1] + off[1])
    info = subprocess.run([binp, 'inspect', pes], capture_output=True, text=True).stdout
    import re
    g = re.search(r'thickest ([\d.]+) fills', info)
    return {'most': round(most, 3), 'engine': (d.get('engine') or {}).get('fills'), 'inspect': float(g.group(1)) if g else None,
            'spot_mm': [round(spot[0], 2), round(spot[1], 2)], 'spot_on_text': on_mask(mask, [spot]) > 0,
            'by_cat': by_cat, 'elements': [(round(v, 3), k, cat.get(int(k.split('#')[-1]), ('', ''))[1]) for v, k in els],
            'tops_over_0.3': sum(1 for v, k in els if v >= 0.3),
            'rows_pieces': sum(1 for el in tops if (d['kinds'].get(d['elements'][el]) or {}).get('rows')),
            'rows_pieces_text': sum(1 for el, c in cat.items() if c[0] == 'rows piece of lettering')}


def c_file(kind, m):
    dst = f"{QL}/{kind}/design-st-main/sewn/{m['name']}-C-0.dst"
    seg = CS.read(dst)                                   # (x, y, x', y', jump, block), 0.1 mm, y down
    centre, mask = drawing(kind, m)
    pts = [(s[0] / 10, s[1] / 10, s[2] / 10, s[3] / 10, s[4], s[5]) for s in seg]
    sewnp = [p for p in pts if not p[4]]
    xs = [v for p in sewnp for v in (p[0], p[2])]; ys = [v for p in sewnp for v in (p[1], p[3])]
    off = (centre[0] - (min(xs) + max(xs)) / 2, centre[1] - (min(ys) + max(ys)) / 2)
    runs, cur = [], []
    for p in pts:
        if p[4]:
            if cur: runs.append(cur); cur = []
        else: cur.append(p)
    if cur: runs.append(cur)
    keys, kix, segs = [], {}, []
    for r in runs:
        v = [(p[2] - p[0], p[3] - p[1]) for p in r]
        L = [math.hypot(*w) for w in v]
        rev = n = 0
        for (ax, ay), (bx, by), la, lb in zip(v, v[1:], L, L[1:]):
            if la < 1e-6 or lb < 1e-6: continue
            n += 1; rev += (ax * bx + ay * by) / la / lb < -0.866
        fam = 'satin' if n and rev / n > 0.6 else 'fill' if n and rev / n > 0.04 else 'run'
        text = on_mask(mask, [(p[2] + off[0], p[3] + off[1]) for p in r]) >= 0.5
        where = 'lettering' if text else 'drawing'
        # the run's main direction (fills): the most common angle of its stitches over 0.6 mm, mod 180
        ang = [math.degrees(math.atan2(w[1], w[0])) % 180 for w, l in zip(v, L) if l > 0.6]
        main_ang = float(np.median(ang)) if ang else 0.0
        a = 0
        while a < min(6, len(r)) and L[a] <= 0.6: a += 1
        b = 0
        while b < min(6, len(r) - a) and L[len(r) - 1 - b] <= 0.6: b += 1
        for i, p in enumerate(r):
            if i < a or i >= len(r) - b: key = 'lock-like'
            elif fam == 'fill' and L[i] > 0.6 and min(abs((math.degrees(math.atan2(v[i][1], v[i][0])) % 180) - main_ang), 180 - abs((math.degrees(math.atan2(v[i][1], v[i][0])) % 180) - main_ang)) > 20:
                key = f'travel in fill of {where}'
            else: key = f'{fam} of {where} (block {p[5]})'
            if key not in kix: kix[key] = len(keys); keys.append(key)
            segs.append((p[0], p[1], p[2], p[3], kix[key]))
    most, f, at = window(segs, len(keys))
    split = {k: round(float(v), 3) for k, v in zip(keys, f) if v > 1e-3}
    by_cat = {}
    for k, v in split.items():
        c = k.split(' (block')[0]; by_cat[c] = round(by_cat.get(c, 0) + v, 3)
    spot = (at[0] + off[0], at[1] + off[1])
    return {'most': round(most, 3), 'spot_mm': [round(spot[0], 2), round(spot[1], 2)], 'spot_on_text': on_mask(mask, [spot]) > 0,
            'by_cat': by_cat, 'split': split}


def main():
    a = sys.argv[1:]; binp, label = a[0], a[1]; a = a[2:]
    env, want, do_c = {}, [], False
    while a:
        x = a.pop(0)
        if x == '--env': k, v = a.pop(0).split('=', 1); env[k] = v
        elif x == '--c': do_c = True
        else: want.append(x)
    od = f'{HERE}/out/q1s-{label}'; os.makedirs(od, exist_ok=True)
    for kind, m in pictures(want):
        row = {'name': m['name'], 'kind': kind, 'ours': ours(binp, label, kind, m, env)}
        if do_c: row['C'] = c_file(kind, m)
        json.dump(row, open(f"{od}/{m['name']}.json", 'w'), indent=1)
        o = row['ours']
        print(f"{kind} {m['name']}: ours {o.get('most')} (engine {o.get('engine') and round(o['engine'], 2)}, file {o.get('inspect')}) text {o.get('spot_on_text')} "
              f"{dict(sorted(o.get('by_cat', {}).items(), key=lambda kv: -kv[1]))}", flush=True)
        if do_c:
            c = row['C']; print(f"   C {c['most']} text {c['spot_on_text']} {dict(sorted(c['by_cat'].items(), key=lambda kv: -kv[1]))}", flush=True)


if __name__ == '__main__':
    main()
