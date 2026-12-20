"""Round 6 item 1: which stitches lie past the drawn edge (design sets, placement 0, never unseen).
python3 -I past6.py LABEL=BIN [LABEL=BIN...] -- NAME...
For each picture: plan dumps (SC_X_DUMP_PLAN, the design's own frame) of every build; the drawing as the scorer paints it
(score_lp.drawn, 8 px a mm); every build laid on the drawing in the FIRST build's frame (the first build's scorer shift and
its dump-to-DST offset), so a build whose stitch box moves is not moved with it. Each stitch's distance past the painted
shape (the most of points along it and 0.2 mm either side, as the scorer's 0.4 mm line), its element, role, and kind:
row (along the piece's rows), turn (0.6 mm or less across), travel (longer, across), lock, underlay. Lists every
stitch of a later build past the first build's worst; the scorer's own `past` of each build beside it."""
import json, math, os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
sys.path.insert(0, '/home/claude/work/notes/logo-patch-work')
import score_lp as S
sys.path.insert(0, '/home/claude/work/notes/x-photos-work')
import photos
QL = '/home/claude/work/notes/quality-loop-work/sets'; K = 8
args = sys.argv[1:]; cut = args.index('--')
builds = [a.split('=', 1) for a in args[:cut]]; names = args[cut + 1:]
kind_of = lambda n: 'patches' if n[:2] in ('dp', 'qp') else 'text' if n[:2] == 'qt' else 'logos'
os.makedirs('out/past6', exist_ok=True)
SCORED = {'main': 'st-main', 'near': 'st5-ebn'}


def dump(lab, binp, kind, n):
    p = f'out/past6/{n}-{lab}.dump.json'
    if not os.path.exists(p):
        subprocess.run([binp, 'plan', f'{QL}/{kind}/design/svg/{n}.svg', '--auto', '-o', f'out/past6/{n}-{lab}.pes'],
                       env=dict(os.environ, SC_X_DUMP_PLAN=p, SC_X_BEST_LOG=f'out/past6/{n}-{lab}.ways'), capture_output=True)
    return json.load(open(p))


def classify(d):
    """Per stitch: 'row', 'turn', 'travel', 'lock', 'underlay' (rows' direction per element: its most common angle)."""
    ang = {}
    for q in d['sewn']:
        if q[2] == 'Top' and q[3] == 'Top':
            L = math.hypot(q[6] - q[4], q[7] - q[5])
            if L > 0.5: ang.setdefault(q[1], []).append(round(math.degrees(math.atan2(q[7] - q[5], q[6] - q[4])) % 180))
    main_ang = {e: max(set(v), key=v.count) for e, v in ang.items()}
    out = []
    for i, q in enumerate(d['sewn']):
        if i > 0 and d['sewn'][i - 1][1] != q[1]: out.append('move in (sewn between pieces)'); continue
        if 'Lock' in (q[2], q[3]): out.append('lock'); continue
        if 'Underlay' in (q[2], q[3]): out.append('underlay'); continue
        L = math.hypot(q[6] - q[4], q[7] - q[5]); a = math.degrees(math.atan2(q[7] - q[5], q[6] - q[4])) % 180
        m = main_ang.get(q[1])
        along = m is not None and min(abs(a - m), 180 - abs(a - m)) < 8
        out.append('row' if along and L > 0.2 else 'turn' if L <= 0.6 else 'travel')
    return out


for n in names:
    kind = kind_of(n); m = [x for x in json.load(open(f'{QL}/{kind}/design/set.json')) if x['name'] == n][0]
    S.HERE = f'{QL}/{kind}/design'; lab, pal, cols = S.drawn(m)
    painted = lab >= 0; dist = ndimage.distance_transform_edt(~painted) / K
    H, W = dist.shape
    first = None; rows = []
    for lb, binp in builds:
        d = dump(lb, binp, kind, n)
        if lb in SCORED:
            r = json.load(open(f'{QL}/{kind}/design-{SCORED[lb]}/rows/{n}.json'))['main']
            a = photos.decode(f'{QL}/{kind}/design-{SCORED[lb]}/sewn/{n}-main-0.dst')
        else:
            dst = f'out/past6/{n}-{lb}.dst'
            if not os.path.exists(dst): subprocess.run([binp, 'plan', f'{QL}/{kind}/design/svg/{n}.svg', '--auto', '-o', dst], capture_output=True)
            r = {'past': float('nan'), 'shift': [0, 0]}; a = photos.decode(dst)
        s = a[a[:, 2] == 0]
        xs = [v for q in d['sewn'] for v in (q[4], q[6])]; ys = [v for q in d['sewn'] for v in (q[5], q[7])]
        u = ((s[:, 0].max() + s[:, 0].min()) / 2 - (max(xs) + min(xs)) / 2, (s[:, 1].max() + s[:, 1].min()) / 2 - (max(ys) + min(ys)) / 2)
        if first is None: first = (u[0] + r['shift'][0], u[1] + r['shift'][1])
        off = first
        kinds = classify(d); way = {}
        if os.path.exists(f'out/past6/{n}-{lb}.ways'):
            for line in open(f'out/past6/{n}-{lb}.ways'):
                e, k, _ = line.split('\t'); way[e] = k
        # The scorer's raster (score_lp.top_image: a 0.4 mm line, 8 px a mm), each stitch drawn with its own index.
        im = Image.new('I', (W, H), 0); dr = ImageDraw.Draw(im); wpx = max(1, round(0.4 * K))
        for i, q in enumerate(d['sewn']):
            dr.line([((q[4] + off[0]) * K, (q[5] + off[1]) * K), ((q[6] + off[0]) * K, (q[7] + off[1]) * K)], fill=i + 1, width=wpx)
        idx = np.array(im); thread = idx > 0
        per = {}
        for y, x in zip(*np.nonzero(thread)):
            i = idx[y, x] - 1; per[i] = max(per.get(i, 0.0), float(dist[y, x]))
        found = []
        for i, dd in per.items():
            q = d['sewn'][i]; el = d['elements'][q[1]] if q[1] is not None else '?'
            found.append((dd, el, kinds[i], round(math.hypot(q[6] - q[4], q[7] - q[5]), 2), way.get(el, '-'), (round(q[4] + off[0], 1), round(q[5] + off[1], 1))))
        worst = max(f[0] for f in found)
        rows.append((lb, r['past'], worst, found))
    base = rows[0][2]
    print(f'\n### {n}: scorer past ' + ', '.join(f'{lb} {p:.2f}' for lb, p, _, _ in rows)
          + '; in the first build\'s frame, worst ' + ', '.join(f'{lb} {w:.2f}' for lb, _, w, _ in rows))
    for lb, _, w, found in rows[1:]:
        over = sorted((f for f in found if f[0] > base + 1e-6), reverse=True)
        print(f'- {lb}: {len(over)} stitches past {rows[0][0]}\'s worst {base:.2f}')
        for f in over[:12]: print(f'  - {f[0]:.2f} mm {f[1]} ({f[4]}) {f[2]} {f[3]} mm at {f[5]}')
