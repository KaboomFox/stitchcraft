"""EXPERIMENT: the even zigzag on closed shapes that are not circles (invented outlines, stroked), and on open
columns of the ten shapes. Main against even: stitches, moves without sewing, most thread in any 1 mm2,
needle holes per mm2, and for the outlines how much of the stroke is left bare."""
import math, os, re, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, '/home/claude/work/notes/x-letters-stack-work')
import dst2json
S = '/home/claude/work/targets/x-stack/debug/stitch'
PX, THREAD = 40, 0.4

def pts_of(kind):
    if kind == 'square': return [(-7, -7), (7, -7), (7, 7), (-7, 7)]
    if kind == 'triangle': return [(0, -8), (8, 6), (-8, 6)]
    if kind == 'hexagon': return [(8 * math.cos(math.radians(60 * k)), 8 * math.sin(math.radians(60 * k))) for k in range(6)]
    if kind == 'star': return [((8 if k % 2 == 0 else 3.6) * math.sin(math.radians(36 * k)), -(8 if k % 2 == 0 else 3.6) * math.cos(math.radians(36 * k))) for k in range(10)]
    if kind == 'oval': return [(9 * math.cos(t), 5 * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 73)[:-1]]
    if kind == 'heart': return [(0.5 * 16 * math.sin(t) ** 3, -0.5 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))) for t in np.linspace(0, 2 * math.pi, 97)[:-1]]
    if kind == 'drop': return [(0, -9)] + [(6 * math.sin(t), 2 - 6 * math.cos(t)) for t in np.linspace(math.radians(50), math.radians(310), 40)]
KINDS = ['square', 'triangle', 'hexagon', 'star', 'oval', 'heart', 'drop']

def write(name, kind, w):
    p = pts_of(kind); size = 26; c = size / 2
    d = 'M' + ' L'.join(f'{x + c:.3f},{y + c:.3f}' for x, y in p) + ' Z'
    open(f'svg/{name}.svg', 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}mm" height="{size}mm" viewBox="0 0 {size} {size}">'
                                       f'<path d="{d}" fill="none" stroke="#202020" stroke-width="{w}" stroke-linejoin="miter"/></svg>\n')

def plan(svg, out, sets=(), env_extra=None):
    env = dict(os.environ, SC_X_RULES='flat', **(env_extra or {}))
    args = [S, 'plan', svg, '--auto', '-o', out + '.pes']
    for kv in sets: args += ['--set', kv]
    r = subprocess.run(args, env=env, capture_output=True, text=True)
    if r.returncode: print('FAILED', out, r.stderr[-200:]); return None
    subprocess.run([S, 'convert', '-o', out + '.dst', out + '.pes'], capture_output=True)
    return dst2json.decode(out + '.dst')

def numbers(pts):
    a = np.array(pts, float); a[:, :2] /= 10; xs = []; moves = 0; travel = 0.0; i = 1
    while i < len(a):
        if a[i, 2] == 1:
            j = i
            while j < len(a) and a[j, 2] == 1: j += 1
            moves += 1; travel += float(np.hypot(*(a[j - 1, :2] - a[i - 1, :2]))); i = j
        else: i += 1
    for p, q in zip(a, a[1:]):
        if q[2]: continue
        L = np.hypot(*(q[:2] - p[:2])); n = max(1, int(L / 0.02)); t = (np.arange(n) + .5) / n
        xs.append(np.c_[p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, np.full(n, L / n)])
    s = np.vstack(xs); sewn = a[a[:, 2] == 0][:, :2]; best = 0; holes = 0
    for ox in np.arange(5) / 5:
        for oy in np.arange(5) / 5:
            c = np.floor(s[:, :2] + [ox, oy]).astype(int); u, inv = np.unique(c, axis=0, return_inverse=True); best = max(best, np.bincount(inv.ravel(), weights=s[:, 2]).max())
            _, cnt = np.unique(np.floor(sewn + [ox, oy]).astype(int), axis=0, return_counts=True); holes = max(holes, cnt.max())
    return dict(stitches=len(sewn), moves=moves, travel=travel, thread=best, holes=int(holes))

def bare(pts, kind, w):
    from shapely.geometry import Polygon
    ring = Polygon(pts_of(kind)).exterior.buffer(w / 2, join_style=2, mitre_limit=4)
    half = 13; n = 2 * half * PX; im = Image.new('1', (n, n), 0); dr = ImageDraw.Draw(im); to = lambda x, y: ((x + half) * PX, (y + half) * PX)
    dr.polygon([to(x, y) for x, y in ring.exterior.coords], fill=1)
    for hole in ring.interiors: dr.polygon([to(x, y) for x, y in hole.coords], fill=0)
    inside = np.array(im, bool)
    bx0, by0, bx1, by1 = ring.bounds; ox, oy = (bx0 + bx1) / 2, (by0 + by1) / 2  # the file's origin is the middle of the drawing
    a = np.array(pts, float); a[:, :2] /= 10; a[:, 0] += ox; a[:, 1] += oy; th = Image.new('1', (n, n), 0); dr = ImageDraw.Draw(th); r = THREAD * PX / 2
    for p, q in zip(a, a[1:]):
        if q[2]: continue
        dr.line([to(*p[:2]), to(*q[:2])], fill=1, width=int(THREAD * PX))
        for e in (to(*p[:2]), to(*q[:2])): dr.ellipse([e[0] - r, e[1] - r, e[0] + r, e[1] + r], fill=1)
    thread = np.array(th, bool)
    pic = np.full((n, n, 3), 255, np.uint8); pic[inside] = (40, 110, 220); pic[thread] = (70, 70, 70)
    return 100 * (inside & ~thread).sum() / inside.sum(), Image.fromarray(pic)

if __name__ == '__main__':
    F = lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', k)
    print('CLOSED OUTLINES  main / even:  stitches | most thread in 1 mm2 | holes per mm2 | bare %')
    cells = []
    for kind in KINDS:
        for w in (1.5, 2.4):
            name = f'{kind}-w{w}'; write(name, kind, w); row = []; pics = []
            for v, sets in (('main', ()), ('even', ('auto_even_zigzag_below_mm=5',))):
                pts = plan(f'svg/{name}.svg', f'out/{name}-{v}', sets); m = numbers(pts); m['bare'], pic = bare(pts, kind, w); row.append(m); pics.append(pic)
            a, b = row
            print(f"{name}\t{a['stitches']} / {b['stitches']}\t{a['thread']:.1f} / {b['thread']:.1f}\t{a['holes']} / {b['holes']}\t{a['bare']:.1f} / {b['bare']:.1f}")
            if w == 1.5: cells.append((name, pics))
    T = 300; im = Image.new('RGB', (len(cells) * (T + 8) + 10, 2 * T + 70), 'white'); dr = ImageDraw.Draw(im)
    for i, (name, pics) in enumerate(cells):
        dr.text((10 + i * (T + 8), 8), name, fill='black', font=F(18))
        for k, p in enumerate(pics):
            box = p.getbbox(); q = p.crop((120, 120, p.width - 120, p.height - 120)).resize((T, T), Image.LANCZOS); im.paste(q, (10 + i * (T + 8), 36 + k * (T + 6)))
    im.save('out/closed.png'); print(im.size)
    sys.exit(0)
    print('\nOPEN COLUMNS on the ten shapes  main / open even (ends as on main) / open even with ends chosen:  moves | travel mm | most thread in 1 mm2 | holes')
    D = '/home/claude/work/notes/x-shapes-work/svg'
    for f in sorted(os.listdir(D)):
        n = f[:-4]; rows = []
        for v, sets, env in (('m', (), None), ('o', ('auto_even_zigzag_below_mm=2', 'auto_even_zigzag_open=true'), None),
                             ('oe', ('auto_even_zigzag_below_mm=2', 'auto_even_zigzag_open=true'), {'SC_X_ENDS': 'end,rail,ahead,pen'}),
                             ('o5', ('auto_even_zigzag_below_mm=5', 'auto_even_zigzag_open=true'), None)):
            rows.append(numbers(plan(f'{D}/{f}', f'out/open-{n}-{v}', sets, env)))
        g = lambda k, fmt='{}': ' / '.join(fmt.format(r[k]) for r in rows)
        print(f"{n}\t{g('moves')}\t{g('travel','{:.0f}')}\t{g('thread','{:.1f}')}\t{g('holes')}")
