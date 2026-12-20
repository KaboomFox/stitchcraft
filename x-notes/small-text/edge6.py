"""Round 6 item 1 close views: python3 -I edge6.py OUT.png NAME:X:Y[:R]... (X, Y in the drawing's mm, R half-size mm).
Each row: main | near, the painted shape grey (as the scorer paints it), every stitch of the build laid in main's frame
(past6.py's), thread 0.4 mm wide at 40 px a mm: rows blue, turns green, travel orange, locks black, underlay purple;
the pixels past the shape by more than main's worst red. Dumps from out/past6."""
import json, math, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
sys.argv, rest = sys.argv[:1], sys.argv[1:]
import importlib.util
out, specs = rest[0], rest[1:]
sys.path.insert(0, '/home/claude/work/notes/logo-patch-work'); sys.path.insert(0, '/home/claude/work/notes/x-photos-work')
import score_lp as S, photos
QL = "/home/claude/work/notes/quality-loop-work/sets"; K = 8; Z = int(__import__("os").environ.get("ZOOM", "40"))
kind_of = lambda n: 'patches' if n[:2] in ('dp', 'qp') else 'text' if n[:2] == 'qt' else 'logos'
src = open('past6.py').read(); cls = src[src.index('def classify'):src.index('\n\nfor n in names')]
exec(cls)
COL = dict(row=(40, 90, 220), turn=(30, 160, 60), travel=(240, 140, 20), lock=(0, 0, 0), underlay=(150, 60, 170))
rows = []
for spec in specs:
    p = spec.split(':'); n, X, Y = p[0], float(p[1]), float(p[2]); R = float(p[3]) if len(p) > 3 else 2.0
    kind = kind_of(n); m = [x for x in json.load(open(f'{QL}/{kind}/design/set.json')) if x['name'] == n][0]
    S.HERE = f'{QL}/{kind}/design'; lab, _, _ = S.drawn(m); painted = lab >= 0; dist = ndimage.distance_transform_edt(~painted) / K
    r = json.load(open(f'{QL}/{kind}/design-st-main/rows/{n}.json'))['main']
    a = photos.decode(f'{QL}/{kind}/design-st-main/sewn/{n}-main-0.dst'); s = a[a[:, 2] == 0]
    panels = []; worst = None
    for lb in ('main', 'near'):
        d = json.load(open(f'out/past6/{n}-{lb}.dump.json'))
        if lb == 'main':
            dm = d; xs = [v for q in d['sewn'] for v in (q[4], q[6])]; ys = [v for q in d['sewn'] for v in (q[5], q[7])]
            off = ((s[:, 0].max() + s[:, 0].min()) / 2 - (max(xs) + min(xs)) / 2 + r['shift'][0], (s[:, 1].max() + s[:, 1].min()) / 2 - (max(ys) + min(ys)) / 2 + r['shift'][1])
        x0, y0 = X - R, Y - R; Wd = int(2 * R * Z)
        im = Image.new('RGB', (Wd, Wd + 16), 'white'); dr = ImageDraw.Draw(im)
        crop = painted[int(y0 * K):int((Y + R) * K), int(x0 * K):int((X + R) * K)]
        g = Image.fromarray(np.where(crop, 215, 250).astype(np.uint8)).resize((Wd, Wd), Image.NEAREST).convert('RGB'); im.paste(g, (0, 16))
        # thread pixels past main's worst, red underneath
        raster = Image.new('L', painted.shape[::-1], 0); rd = ImageDraw.Draw(raster)
        for q in d['sewn']: rd.line([((q[4] + off[0]) * K, (q[5] + off[1]) * K), ((q[6] + off[0]) * K, (q[7] + off[1]) * K)], fill=1, width=3)
        th = np.array(raster) > 0
        if worst is None: worst = float(dist[th].max())
        bad = th & (dist > worst + 1e-6)
        bc = bad[int(y0 * K):int((Y + R) * K), int(x0 * K):int((X + R) * K)]
        for yy, xx in zip(*np.nonzero(bc)): dr.rectangle((xx * Z / K, 16 + yy * Z / K, (xx + 1) * Z / K, 16 + (yy + 1) * Z / K), fill=(255, 60, 60))
        f = lambda px, py: ((px + off[0] - x0) * Z, (py + off[1] - y0) * Z + 16)
        for q, k in zip(d['sewn'], classify(d)):
            dr.line([f(q[4], q[5]), f(q[6], q[7])], fill=COL[k], width=2)
        dr.rectangle((0, 0, Wd, 15), fill='white'); dr.text((2, 2), f'{n} {lb} at ({X}, {Y}); red past {worst:.2f}', fill=(0, 0, 0))
        panels.append(im)
    w = sum(i.width for i in panels) + 10; row = Image.new('RGB', (w, panels[0].height + 6), 'white'); x = 0
    for i in panels: row.paste(i, (x, 0)); x += i.width + 10
    rows.append(row)
W = max(r.width for r in rows); page = Image.new('RGB', (W, sum(r.height for r in rows)), 'white'); y = 0
for r in rows: page.paste(r, (0, y)); y += r.height
page.save(out); print(out, page.size)
