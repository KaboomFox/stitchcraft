"""EXPERIMENT: narrow rings as main sews them and as an even zigzag. Writes one drawing per ring (a circle
stroked, or an annulus filled), plans each both ways, and measures thread against the ring itself: stitches,
bare ring, the widest bare spot, thread past the edge, needle holes per square millimetre and the thickest spot."""
import subprocess, sys, os, re, json
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage
sys.path.insert(0, '/home/claude/work/notes/x-letters-stack-work')
import dst2json

S = '/home/claude/work/targets/x-stack/debug/stitch'
PX, THREAD = 40, 0.4
# name, diameter of the centre line (mm), width (mm), kind
RINGS = [('d12-w1.0', 12, 1.0, 'stroke'), ('d12-w1.5', 12, 1.5, 'stroke'), ('d12-w2.0', 12, 2.0, 'stroke'), ('d12-w2.4', 12, 2.4, 'stroke'),
         ('d6-w1.2', 6, 1.2, 'stroke'), ('d20-w1.5', 20, 1.5, 'stroke'), ('d8-w1.5-filled', 8, 1.5, 'fill'), ('d12-w3.0', 12, 3.0, 'stroke')]

def write(name, d, w, kind):
    size = d + w + 6; c = size / 2; r = d / 2
    if kind == 'stroke':
        body = f'<circle cx="{c}" cy="{c}" r="{r}" fill="none" stroke="#202020" stroke-width="{w}"/>'
    else:
        ro, ri = r + w / 2, r - w / 2
        body = (f'<path fill-rule="evenodd" fill="#202020" d="M{c-ro},{c} a{ro},{ro} 0 1,0 {2*ro},0 a{ro},{ro} 0 1,0 {-2*ro},0 Z '
                f'M{c-ri},{c} a{ri},{ri} 0 1,0 {2*ri},0 a{ri},{ri} 0 1,0 {-2*ri},0 Z"/>')
    open(f'svg/{name}.svg', 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}mm" height="{size}mm" viewBox="0 0 {size} {size}">{body}</svg>\n')

def plan(name, variant):
    extra = [] if variant == 'main' else ['--set', 'auto_even_zigzag_below_mm=5']
    env = dict(os.environ, SC_X_RULES='flat')
    out = f'out/{name}-{variant}'
    r = subprocess.run([S, 'plan', f'svg/{name}.svg', '--auto', '-o', out + '.pes'] + extra, env=env, capture_output=True, text=True)
    if r.returncode: print('FAILED', name, variant, r.stderr[-300:]); return None
    subprocess.run([S, 'convert', '-o', out + '.dst', out + '.pes'], capture_output=True)
    subprocess.run([S, 'preview', '--style', 'realistic', '--scale', '24', '-o', out + '.png', out + '.pes'], capture_output=True)
    info = subprocess.run([S, 'inspect', out + '.pes'], capture_output=True, text=True).stdout
    thick = float(re.search(r'thickest ([\d.]+) fills', info).group(1))
    return dst2json.decode(out + '.dst'), thick

def measure(pts, d, w):
    a = np.array(pts, float); a[:, :2] /= 10.0
    # the file's origin is the middle of the drawing: the ring's centre
    half = d / 2 + w / 2 + 1.5; n = int(2 * half * PX)
    yy, xx = np.mgrid[0:n, 0:n]; rr = np.hypot((xx + .5) / PX - half, (yy + .5) / PX - half)
    inside = (rr >= d / 2 - w / 2) & (rr <= d / 2 + w / 2)
    im = Image.new('1', (n, n), 0); dr = ImageDraw.Draw(im); to = lambda p: ((p[0] + half) * PX, (p[1] + half) * PX); r = THREAD * PX / 2
    for p, q in zip(a, a[1:]):
        if q[2]: continue
        dr.line([to(p), to(q)], fill=1, width=int(THREAD * PX))
        for e in (to(p), to(q)): dr.ellipse([e[0] - r, e[1] - r, e[0] + r, e[1] + r], fill=1)
    thread = np.array(im, bool)
    bare = inside & ~thread
    widest = 2 * (ndimage.distance_transform_edt(~thread) * inside).max() / PX
    past = (ndimage.distance_transform_edt(~inside) / PX * (thread & ~inside)).max()
    sewn = a[a[:, 2] == 0][:, :2]; holes = 0
    for ox in (0, .25, .5, .75):
        for oy in (0, .25, .5, .75):
            _, c = np.unique(np.floor(sewn + [ox, oy]).astype(int), axis=0, return_counts=True); holes = max(holes, c.max())
    pic = np.full((n, n, 3), 255, np.uint8); pic[inside] = (40, 110, 220); pic[thread] = (70, 70, 70)
    return dict(stitches=len(sewn), bare=100 * bare.sum() / inside.sum(), widest=widest, past=past, holes=int(holes)), Image.fromarray(pic)

if __name__ == '__main__':
    F = lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', k)
    rows = []; cells = []
    for name, d, w, kind in RINGS:
        write(name, d, w, kind); row = [name]; pics = []
        for variant in ('main', 'even'):
            got = plan(name, variant)
            if not got: continue
            pts, thick = got; m, pic = measure(pts, d, w); m['thick'] = thick; row.append(m); pics.append((pic, Image.open(f'out/{name}-{variant}.png').convert('RGB')))
        rows.append(row); cells.append((name, pics))
    print('ring\tstitches\tbare %\twidest bare mm\tpast edge mm\tholes/mm2\tthickest fills   (main / even)')
    for name, a, b in rows:
        f = lambda k, fmt: f"{fmt.format(a[k])} / {fmt.format(b[k])}"
        print(f"{name}\t{f('stitches','{}')}\t{f('bare','{:.1f}')}\t{f('widest','{:.2f}')}\t{f('past','{:.2f}')}\t{f('holes','{}')}\t{f('thick','{:.2f}')}")
    json.dump(rows, open('out/rows.json', 'w'))
    # picture: per ring a row of four: cover main, cover even, sewn-look main, sewn-look even (each fitted to 300 px)
    T = 300; im = Image.new('RGB', (4 * T + 50 + 170, len(cells) * (T + 16) + 50), 'white'); dr = ImageDraw.Draw(im)
    for k, t in enumerate(['thread over the ring: main', 'even zigzag', 'as sewn: main', 'even zigzag']): dr.text((170 + k * (T + 10), 12), t, fill='black', font=F(18))
    for i, (name, pics) in enumerate(cells):
        y = 45 + i * (T + 16); dr.text((8, y + T // 2 - 10), name, fill=(60, 60, 60), font=F(18))
        for k, p in enumerate([pics[0][0], pics[1][0], pics[0][1], pics[1][1]]):
            q = p.copy(); q.thumbnail((T, T), Image.LANCZOS); im.paste(q, (170 + k * (T + 10) + (T - q.width) // 2, y + (T - q.height) // 2))
    im.save('out/rings.png'); print(im.size)
