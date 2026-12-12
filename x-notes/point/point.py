"""EXPERIMENT x/point, part 1: a corner sharper than the miter limit sews its point (SC_X_POINT). Invented samples
written as closed.py does, planned by the branch with the base switches and with SC_X_POINT, by C for reference,
and measured against the stroke as Chromium paints it with the drawing's limit (4) and with a large one.
Nothing here goes into the repository.

    python3 -I point.py [run] [pics] [NAME-FILTER]
"""
import json, math, os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage
sys.path.insert(0, '/home/claude/work/notes/x-letters-stack-work'); sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'retest'))
import dst2json

HERE = '/home/claude/work/notes/x-point-work'
BR = '/home/claude/work/targets/x-point/debug/stitch'
C_BIN = os.environ.get('C_BIN', '')  # the other program (C), when it is installed
THREAD = 0.4
SIZE = 60          # canvas, mm: room for the large limit's spikes near the drawing
PX = 20            # pixels a millimetre for the painted stroke
BIG = 100          # the large miter limit
F = lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', k)
BASE = {'SC_X_BEVEL': '1'}


def heart():
    return [(0.5 * 16 * math.sin(t) ** 3, -0.5 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)))
            for t in np.linspace(0, 2 * math.pi, 97)[:-1]]


def crescent():
    # Outer circle r 16 at the origin, inner r 15 at (6.5, 0): two cusps 24 deg apart, the body 7.5 mm across at its
    # widest, so that a hole stays open inside a 4 mm stroke (a first, thinner crescent was all stroke at 4 mm).
    R, r, d = 16.0, 15.0, 6.5
    x = (d * d + R * R - r * r) / (2 * d); y = math.sqrt(R * R - x * x)
    a0 = math.atan2(y, x); b0 = math.atan2(y, x - d)
    outer = [(R * math.cos(t), R * math.sin(t)) for t in np.linspace(a0, 2 * math.pi - a0, 80)]
    inner = [(d + r * math.cos(t), r * math.sin(t)) for t in np.linspace(2 * math.pi - b0, b0, 80)[1:-1]]
    return [(px + 5.0, py) for px, py in outer + inner]


def shape(kind):
    """(points, closed)."""
    if kind == 'heart': return heart(), True
    # A drop whose sides come into its tip curving, 18 deg apart (closed.py's drop turns only 115 deg at its tip).
    if kind == 'drop': return [(7 * math.sin(t) * math.sin(t / 2) ** 1.5, -9 * math.cos(t) + 1) for t in np.linspace(0, 2 * math.pi, 73)[:-1]], True
    if kind == 'diamond':
        a = 9.0; b = a * math.tan(math.radians(15))
        return [(0, -a), (b, 0), (0, a), (-b, 0)], True
    if kind == 'star':
        return [((9 if k % 2 == 0 else 9 * 0.381966) * math.sin(math.radians(36 * k)), -(9 if k % 2 == 0 else 9 * 0.381966) * math.cos(math.radians(36 * k))) for k in range(10)], True
    if kind == 'crescent': return crescent(), True
    # Part 2's outlines, as x/corners drew them.
    if kind == 'square': return [(-7, -7), (7, -7), (7, 7), (-7, 7)], True
    if kind == 'triangle': return [(0, -8), (8, 6), (-8, 6)], True
    if kind == 'star8': return [((8 if k % 2 == 0 else 3.6) * math.sin(math.radians(36 * k)), -(8 if k % 2 == 0 else 3.6) * math.cos(math.radians(36 * k))) for k in range(10)], True
    if kind == 'vee':
        L = 12.0; s, c = math.sin(math.radians(10)), math.cos(math.radians(10))
        return [(-L * s, -L * c + 6), (0, 6), (L * s, -L * c + 6)], False
KINDS = ['heart', 'drop', 'diamond', 'star', 'crescent', 'vee']
WIDTHS = [1.5, 2.4, 4]


def d_of(kind):
    p, closed = shape(kind); c = SIZE / 2
    return 'M' + ' L'.join(f'{x + c:.4f},{y + c:.4f}' for x, y in p) + (' Z' if closed else '')


def write(kind, w, limit=None, px=False):
    """The drawing (limit None: the default 4, as the samples are planned), or the copy Chromium paints."""
    c = SIZE / 2
    lim = '' if limit is None else f' stroke-miterlimit="{limit}"'
    size = f'width="{SIZE * PX}" height="{SIZE * PX}" shape-rendering="crispEdges"' if px else f'width="{SIZE}mm" height="{SIZE}mm"'
    name = f'{kind}-w{w}' + ('' if limit is None else f'-l{limit}')
    path = f'{HERE}/svg/{name}.svg'
    origin = '' if px else (f'<defs><symbol id="inkstitch_origin"><circle r="0.1" fill="#808080"/></symbol></defs>'
                            f'<use xlink:href="#inkstitch_origin" x="{c}" y="{c}"/>')
    open(path, 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" {size} viewBox="0 0 {SIZE} {SIZE}">{origin}'
                          f'<path d="{d_of(kind)}" fill="none" stroke="#000000" stroke-width="{w}" stroke-linejoin="miter"{lim}/></svg>\n')
    return path


def painted(kind, w, limit):
    """The stroke as Chromium paints it, a mask SIZE*PX square, (0, 0) the drawing's middle."""
    cache = f'{HERE}/paint/{kind}-w{w}-l{limit}.png'
    if not os.path.exists(cache):
        svg = write(kind, w, limit, px=True)
        from playwright.sync_api import sync_playwright
        with sync_playwright() as p:
            b = p.chromium.launch(); pg = b.new_page(viewport=dict(width=SIZE * PX, height=SIZE * PX), device_scale_factor=1)
            pg.goto('file://' + svg); pg.screenshot(path=cache, clip=dict(x=0, y=0, width=SIZE * PX, height=SIZE * PX)); b.close()
    return np.array(Image.open(cache).convert('L')) < 128


def run(args, env=None):
    r = subprocess.run(args, capture_output=True, text=True, env=dict(os.environ, **(env or {})))
    return r.returncode, r.stdout + r.stderr


def plan(svg, out, env):
    rc, log = run([BR, 'plan', svg, '--auto', '-o', out + '.pes'], env)
    if rc: print('FAILED', out, log[-300:]); return None, log
    run([BR, 'convert', '-o', out + '.dst', out + '.pes'])
    return dst2json.decode(out + '.dst'), log


def plan_c(svg, out):
    rc, log = run([C_BIN, 'convert', svg, '-o', out + '.dst'])
    if rc: print('FAILED C', out, log[-300:]); return None, log
    run([C_BIN, 'convert', svg, '-o', out + '.pes'])
    return dst2json.decode(out + '.dst'), log


def to_px(x, y):
    return ((x + SIZE / 2) * PX, (y + SIZE / 2) * PX)


def thread_mask(segs):
    im = Image.new('1', (SIZE * PX, SIZE * PX), 0); dr = ImageDraw.Draw(im); r = THREAD * PX / 2
    for p, q in segs:
        dr.line([to_px(*p[:2]), to_px(*q[:2])], fill=1, width=int(THREAD * PX))
        for e in (to_px(*p[:2]), to_px(*q[:2])): dr.ellipse([e[0] - r, e[1] - r, e[0] + r, e[1] + r], fill=1)
    return np.array(im, bool)


def registered(pts, mask):
    """C's DST has its own origin: the shift (mm) that lays its thread best on the painted stroke, the middle of
    the shifts whose overlap is within 0.5 % of the most (FFT correlation, 0.05 mm steps, within 3 mm)."""
    from scipy.signal import fftconvolve
    a = np.array(pts, float); a[:, :2] /= 10
    segs = [(p, q) for p, q in zip(a, a[1:]) if not q[2]]
    th = thread_mask(segs).astype(float)
    corr = fftconvolve(mask.astype(float), th[::-1, ::-1], mode='same')
    c = SIZE * PX // 2; R = 3 * PX
    win = corr[c - R:c + R + 1, c - R:c + R + 1]; ys, xs = np.nonzero(win >= 0.995 * win.max())
    # corr[c + dy, c + dx] is the overlap with the thread moved by (dx, dy) pixels (+1 for the even size).
    return ((xs.mean() - R) + (1 if SIZE * PX % 2 == 0 else 0)) / PX, ((ys.mean() - R) + (1 if SIZE * PX % 2 == 0 else 0)) / PX


def numbers(pts, masks, shift=(0.0, 0.0)):
    a = np.array(pts, float); a[:, :2] /= 10; a[:, 0] += shift[0]; a[:, 1] += shift[1]
    segs = [(p, q) for p, q in zip(a, a[1:]) if not q[2]]
    xs = []
    for p, q in segs:
        L = np.hypot(*(q[:2] - p[:2])); n = max(1, int(L / 0.02)); t = (np.arange(n) + .5) / n
        xs.append(np.c_[p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, np.full(n, L / n)])
    s = np.vstack(xs); sewn = a[a[:, 2] == 0][:, :2]; best = 0; holes = 0
    for ox in np.arange(5) / 5:
        for oy in np.arange(5) / 5:
            c = np.floor(s[:, :2] + [ox, oy]).astype(int); u, inv = np.unique(c, axis=0, return_inverse=True); best = max(best, np.bincount(inv.ravel(), weights=s[:, 2]).max())
            _, cnt = np.unique(np.floor(sewn + [ox, oy]).astype(int), axis=0, return_counts=True); holes = max(holes, cnt.max())
    jumps = 0; i = 1; seen = a[0, 2] == 0
    while i < len(a):
        if a[i, 2] == 1:
            j = i
            while j < len(a) and a[j, 2] == 1: j += 1
            if seen and j < len(a): jumps += 1
            i = j
        else: seen = True; i += 1
    lens = [float(np.hypot(*(q[:2] - p[:2]))) for p, q in segs]; lens = [l for l in lens if l > 0]
    m = dict(stitches=len(sewn), jumps=jumps, thread=float(best), holes=int(holes), longest=max(lens), shortest=min(lens))
    th = thread_mask(segs)
    for lim, mask in masks.items():
        dist = ndimage.distance_transform_edt(~mask) / PX
        ij = np.clip(np.round((s[:, :2] + SIZE / 2) * PX).astype(int), 0, SIZE * PX - 1)
        m[f'past{lim}'] = float(dist[ij[:, 1], ij[:, 0]].max())
        m[f'bare{lim}'] = float(100 * (mask & ~th).sum() / mask.sum())
        m[f'outside{lim}'] = float((th & ~mask).sum() / PX ** 2)
    return m, segs


def draw(segs, masks, k, box):
    x0, y0, x1, y1 = box; W = int((x1 - x0) * k); H = int((y1 - y0) * k)
    im = Image.new('RGB', (W, H), (246, 243, 236)); dr = ImageDraw.Draw(im); to = lambda p: ((p[0] - x0) * k, (p[1] - y0) * k)
    for p, q in segs:
        dr.line([to(p), to(q)], fill=(95, 95, 95), width=max(1, round(THREAD * k)))
    # The painted outlines: the large limit's in orange, the drawing's own (4) in blue, drawn last.
    for lim, colour in ((BIG, (235, 120, 20)), (4, (30, 110, 230))):
        mask = masks[lim]; edge = mask & ~ndimage.binary_erosion(mask)
        ys, xs = np.nonzero(edge)
        X = xs / PX - SIZE / 2; Y = ys / PX - SIZE / 2
        keep = (X >= x0) & (X <= x1) & (Y >= y0) & (Y <= y1)
        for x, y in zip(X[keep], Y[keep]):
            u, v = to((x, y)); dr.rectangle([u - 1, v - 1, u + 1, v + 1], fill=colour)
    return im


def preview(pes, png):
    rc, log = run([BR, 'preview', '--style', 'realistic', '--scale', '8', '-o', png, pes])
    if rc: print('PREVIEW FAILED', pes, log[-200:]); return None
    return Image.open(png).convert('RGB')


WAYS = [('base mitre', dict(BASE, SC_X_CORNERS='mitre')), ('point mitre', dict(BASE, SC_X_CORNERS='mitre', SC_X_POINT='1')),
        ('base square', dict(BASE, SC_X_CORNERS='square')), ('point square', dict(BASE, SC_X_CORNERS='square', SC_X_POINT='1'))]


def slug(label):
    return label.replace(' ', '-')


def measure(only=None):
    rows = []
    for kind in KINDS:
        for w in WIDTHS:
            name = f'{kind}-w{w}'
            if only and only not in name: continue
            svg = write(kind, w); masks = {4: painted(kind, w, 4), BIG: painted(kind, w, BIG)}
            for label, env in WAYS + [('C', None)]:
                out = f'{HERE}/out/{name}-{slug(label)}'
                pts, log = plan_c(svg, out) if env is None else plan(svg, out, env)
                if not pts: rows.append(dict(name=name, way=label, failed=True)); continue
                shift = registered(pts, masks[4]) if env is None else (0.0, 0.0)
                m, _ = numbers(pts, masks, shift); m.update(name=name, way=label, kind=kind, w=w, shift=shift); rows.append(m)
                print(f"{name:16} {label:13} past4 {m['past4']:.2f} pastL {m[f'past{BIG}']:.2f} bare4 {m['bare4']:.1f} thread {m['thread']:.1f} holes {m['holes']} "
                      f"long {m['longest']:.2f} short {m['shortest']:.2f} st {m['stitches']} j {m['jumps']}", flush=True)
    return rows


def table(rows):
    out = ['| sample | way | past stroke, limit 4 mm | past stroke, limit 100 mm | bare % (limit 4) | thread mm/mm2 | holes/mm2 | longest mm | shortest mm | stitches | jumps |',
           '|---|---|---|---|---|---|---|---|---|---|---|']
    for m in rows:
        if m.get('failed'): out.append(f"| {m['name']} | {m['way']} | failed |"); continue
        out.append(f"| {m['name']} | {m['way']} | {m['past4']:.2f} | {m[f'past{BIG}']:.2f} | {m['bare4']:.1f} | {m['thread']:.1f} | {m['holes']} | "
                   f"{m['longest']:.2f} | {m['shortest']:.2f} | {m['stitches']} | {m['jumps']} |")
    return '\n'.join(out)


def pics(only=None):
    os.makedirs(f'{HERE}/pics', exist_ok=True)
    for kind in KINDS:
        for w in WIDTHS:
            name = f'{kind}-w{w}'
            if only and only not in name: continue
            masks = {4: painted(kind, w, 4), BIG: painted(kind, w, BIG)}
            p, _ = shape(kind); P = np.array(p); m = 1.2 + w + 1.5
            box = (P[:, 0].min() - m, P[:, 1].min() - m, P[:, 0].max() + m, P[:, 1].max() + m)
            k = 30 if w < 4 else 24
            cells = []
            for label in ['base mitre', 'point mitre', 'base square', 'point square', 'C']:
                out = f'{HERE}/out/{name}-{slug(label)}'
                if not os.path.exists(out + '.dst'): continue
                pts = dst2json.decode(out + '.dst'); shift = registered(pts, masks[4]) if label == 'C' else (0.0, 0.0); mm, segs = numbers(pts, masks, shift)
                real = preview(out + '.pes', out + '-real.png')
                cells.append((label, draw(segs, masks, k, box), real, mm))
            cw = max(c[1].width for c in cells) + 12
            rw = max((c[2].width for c in cells if c[2]), default=0)
            scale = min(3.0, (cw - 12) / rw) if rw else 1
            reals = [c[2].resize((int(c[2].width * scale), int(c[2].height * scale)), Image.LANCZOS) if c[2] else None for c in cells]
            rh = max((r.height for r in reals if r), default=0)
            H = 70 + cells[0][1].height + 12 + rh + 10
            sheet = Image.new('RGB', (cw * len(cells) + 12, H), 'white'); dr = ImageDraw.Draw(sheet)
            dr.text((10, 6), f'{name}: thread 0.4 mm grey; stroke as painted with limit 4 (blue) and limit {BIG} (orange); below, realistic preview (--scale 8, shown enlarged to the cell)', fill='black', font=F(16))
            for i, ((label, im, _, mm), real) in enumerate(zip(cells, reals)):
                x = 10 + i * cw
                dr.text((x, 28), label, fill='black', font=F(16))
                dr.text((x, 48), f"past {mm['past4']:.2f}/{mm[f'past{BIG}']:.2f} mm, {mm['thread']:.0f} mm/mm2, {mm['holes']} holes, {mm['stitches']} st, {mm['longest']:.1f}-{mm['shortest']:.2f} mm", fill=(80, 80, 80), font=F(12))
                sheet.paste(im, (x, 70))
                if real: sheet.paste(real, (x, 70 + im.height + 12))
            sheet.save(f'{HERE}/pics/point-{name}.png'); print('pic', name, sheet.size, flush=True)


if __name__ == '__main__':
    for d in ('svg', 'out', 'paint', 'pics'): os.makedirs(f'{HERE}/{d}', exist_ok=True)
    args = sys.argv[1:]; only = next((a for a in args if a not in ('run', 'pics')), None)
    if 'run' in args:
        rows = measure(only)
        json.dump(rows, open(f'{HERE}/rows-point{"-" + only if only else ""}.json', 'w'), indent=1)
        print(table(rows))
    if 'pics' in args:
        pics(only)
