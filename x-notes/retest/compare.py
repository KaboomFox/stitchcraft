"""EXPERIMENT: the same inputs through our newest experiment build and through C (the other open digitizer),
drawn by one renderer: thread at 0.4 mm in grey, moves without sewing in red. Nothing here goes into the repository."""
import math, os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dst2json
US = 'stitch-before'
C_BIN = os.environ.get('C_BIN', '')
CORPUS = os.environ.get('FONTS', '')
FACES = {'sans': ('Poppins', CORPUS + '/poppins/Poppins-Regular.ttf', 0.698), 'serif': ('Liberation Serif', CORPUS + '/liberation-serif/LiberationSerif-Regular.ttf', 1341 / 2048)}
F = lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', k)

def run(args, env=None):
    r = subprocess.run(args, capture_output=True, text=True, env=env)
    return r.returncode, (r.stdout + r.stderr)

def decode(pes):
    dst = pes[:-4] + '.dst'
    rc, out = run([US, 'convert', '-o', dst, pes])
    return dst2json.decode(dst) if rc == 0 else None

def numbers(pts):
    a = np.array(pts, float); a[:, :2] /= 10; moves = 0; travel = 0.0; i = 1; sewn_yet = a[0, 2] == 0
    while i < len(a):  # the move from the hoop's middle to the first stitch is not a thread to cut
        if a[i, 2] == 1:
            j = i
            while j < len(a) and a[j, 2] == 1: j += 1
            if sewn_yet and j < len(a): moves += 1; travel += float(np.hypot(*(a[j - 1, :2] - a[i - 1, :2])))
            i = j
        else: sewn_yet = True; i += 1
    xs = []
    for p, q in zip(a, a[1:]):
        if q[2]: continue
        L = np.hypot(*(q[:2] - p[:2])); n = max(1, int(L / 0.05)); t = (np.arange(n) + .5) / n
        xs.append(np.c_[p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, np.full(n, L / n)])
    s = np.vstack(xs); sewn = a[a[:, 2] == 0][:, :2]; best = 0; holes = 0
    lens = [np.hypot(*(q[:2] - p[:2])) for p, q in zip(a, a[1:]) if not q[2]]
    for ox in (0, .25, .5, .75):
        for oy in (0, .25, .5, .75):
            c = np.floor(s[:, :2] + [ox, oy]).astype(int); u, inv = np.unique(c, axis=0, return_inverse=True); best = max(best, np.bincount(inv.ravel(), weights=s[:, 2]).max())
            _, cnt = np.unique(np.floor(sewn + [ox, oy]).astype(int), axis=0, return_counts=True); holes = max(holes, cnt.max())
    w = sewn[:, 0].max() - sewn[:, 0].min(); h = sewn[:, 1].max() - sewn[:, 1].min()
    return dict(stitches=len(sewn), moves=moves, travel=travel, thread=best, holes=int(holes), longest=max(lens), w=w, h=h)

def draw(pts, k, size=None):
    a = np.array(pts, float); a[:, :2] /= 10; b = a[a[:, 2] == 0]; x0, y0 = b[:, 0].min(), b[:, 1].min()
    W = int((b[:, 0].max() - x0) * k) + 24; H = int((b[:, 1].max() - y0) * k) + 24
    im = Image.new('RGB', (W, H), (246, 243, 236)); dr = ImageDraw.Draw(im); to = lambda p: ((p[0] - x0) * k + 12, (p[1] - y0) * k + 12)
    for p, q in zip(a, a[1:]):
        if not q[2]: dr.line([to(p), to(q)], fill=(95, 95, 95), width=max(1, round(0.4 * k)))
    i = 1; sewn_yet = a[0, 2] == 0
    while i < len(a):
        if a[i, 2] == 1:
            j = i
            while j < len(a) and a[j, 2] == 1: j += 1
            if sewn_yet and j < len(a): dr.line([to(a[i - 1]), to(a[j - 1])], fill=(205, 40, 30), width=max(2, round(0.3 * k)))
            i = j
        else: sewn_yet = True; i += 1
    return im

def pair(name, us_pes, zz_pes, k, note=''):
    out = []
    for label, pes in (('Ours (newest)', us_pes), ('C', zz_pes)):
        pts = decode(pes) if pes and os.path.exists(pes) else None
        if not pts or sum(1 for p in pts if not p[2]) < 2:
            im = Image.new('RGB', (300, 200), (246, 243, 236)); ImageDraw.Draw(im).text((20, 90), 'no stitches', fill=(160, 0, 0), font=F(22)); out.append((label, im, None)); continue
        out.append((label, draw(pts, k), numbers(pts)))
    W = sum(max(im.width, 600) for _, im, _ in out) + 30; H = max(im.height for _, im, _ in out) + 84
    sheet = Image.new('RGB', (max(W, 760), H), 'white'); dr = ImageDraw.Draw(sheet); x = 10
    dr.text((10, 6), name + (('   ' + note) if note else ''), fill='black', font=F(22))
    rows = []
    for label, im, n in out:
        cap = f"{label}: " + (f"{n['stitches']} stitches, {n['moves']} threads, {n['travel']:.0f} mm travel" if n else 'failed')
        cap2 = (f"thread in 1 mm2 up to {n['thread']:.0f} mm, holes up to {n['holes']}, longest stitch {n['longest']:.1f} mm" if n else '')
        dr.text((x, 34), cap, fill=(70, 70, 70), font=F(16)); dr.text((x, 56), cap2, fill=(120, 120, 120), font=F(14))
        sheet.paste(im, (x, 80)); x += max(im.width, 600) + 10; rows.append((label, n))
    sheet.save(f'pics/{name}.png')
    return rows

def shape(name, svg, k=7, note=''):
    run([US, 'plan', svg, '--auto', '-o', f'us/{name}.pes'])
    rc, out = run([C_BIN, 'convert', svg, '-o', f'c/{name}.pes'])
    open(f'c/{name}.log', 'w').write(out)
    return pair(name, f'us/{name}.pes', f'c/{name}.pes', k, note)

def text(face, word, height, k):
    fam, path, cap = FACES[face]; name = f"text-{face}-{height}"
    run([US, 'lettering', '--font', path, '--height', str(height), '-o', f'us/{name}.pes', word])
    size = height / cap; w = len(word) * size * 0.75 + 10; h = size * 1.8
    svg = f'svg/{name}.svg'
    open(svg, 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1f}mm" height="{h:.1f}mm" viewBox="0 0 {w:.1f} {h:.1f}"><text x="4" y="{size*1.15:.2f}" font-family="{fam}" font-size="{size:.3f}" fill="#000000">{word}</text></svg>\n')
    rc, out = run([C_BIN, 'convert', svg, '-o', f'c/{name}.pes'])
    open(f'c/{name}.log', 'w').write(out)
    return pair(name, f'us/{name}.pes', f'c/{name}.pes', k, f'"{word}", capitals {height} mm')

if __name__ == '__main__':
    P = lambda x, y: f'{x:.2f},{y:.2f}'
    def bar(x0, y0, x1, y1, w, c):
        dx, dy = x1 - x0, y1 - y0; L = math.hypot(dx, dy); nx, ny = -dy / L * w / 2, dx / L * w / 2
        return f'<path d="M{P(x0+nx,y0+ny)} L{P(x1+nx,y1+ny)} L{P(x1-nx,y1-ny)} L{P(x0-nx,y0-ny)} Z" fill="{c}"/>'
    def svg(name, body, size=80):
        open(f'svg/{name}.svg', 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}mm" height="{size}mm" viewBox="0 0 {size} {size}">\n{body}\n</svg>\n'); return f'svg/{name}.svg'
    sun = '<circle cx="40" cy="40" r="11" fill="#e8c020"/>' + ''.join(bar(40 + 14 * math.cos(math.radians(45 * k)), 40 + 14 * math.sin(math.radians(45 * k)), 40 + 30 * math.cos(math.radians(45 * k)), 40 + 30 * math.sin(math.radians(45 * k)), 4, '#e8c020') for k in range(8))
    treebars = bar(40, 76, 40, 20, 3.2, '#5a3a1a') + ''.join(bar(40, y, 40 + s * dx, y - dy, 3.2, '#5a3a1a') for y, dx, dy in ((60, 18, 14), (46, 14, 12), (32, 10, 10)) for s in (-1, 1))
    todo = sys.argv[1:] or ['shapes', 'outlines', 'text']
    rows = []
    if 'shapes' in todo:
        rows += [('sun', shape('sun', svg('sun', sun)))]
        rows += [('tree-as-bars', shape('tree-as-bars', svg('tree-as-bars', treebars)))]
        D = 'notes/x-shapes-work/svg'
        for n in ['tree', 'flower', 'anchor', 'snowflake', 'dashes', 'block-letters', 'stripes', 'fence', 'chevrons', 'web']:
            rows += [(n, shape(n, f'{D}/{n}.svg'))]
    if 'outlines' in todo:
        D = 'notes/x-rings-work/svg'
        for n in ['star-w2.4', 'heart-w2.4', 'triangle-w2.4', 'square-w2.4', 'oval-w1.5', 'drop-w1.5', 'd12-w1.5', 'd12-w3.0', 'd6-w1.2', 'd12-w1.0']:
            rows += [(n, shape('outline-' + n, f'{D}/{n}.svg', k=16))]
    if 'text' in todo:
        for face in ('sans', 'serif'):
            for h, k, word in ((5, 22, 'Camp Elk fjord'), (8, 16, 'Camp Elk fjord'), (16, 12, 'Camp Elk')):
                rows += [(f'{face} {h}', text(face, word, h, k))]
    for n, r in rows:
        print(n, ' | '.join(f"{l}: " + (f"{m['stitches']} st, {m['moves']} thr, {m['travel']:.0f} mm, thread {m['thread']:.0f}, holes {m['holes']}, longest {m['longest']:.1f}, {m['w']:.0f}x{m['h']:.0f}" if m else 'FAILED') for l, m in r))
