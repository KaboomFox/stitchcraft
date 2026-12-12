"""EXPERIMENT: photos made into 4 to 10 flat colours, the same traced shapes sewn by our newest experiment build
and by C (the other open digitizer), and measured against the flat-colour picture itself: how much of the picture
shows the right thread on top. Sample photos are the ones two Python libraries ship with; nothing here goes into
the repository."""
import os, re, subprocess, sys
import numpy as np, cv2
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage
from sklearn.cluster import KMeans
US = os.environ.get('STITCH', 'stitch')      # this branch's `stitch`, built for release
C_BIN = os.environ.get('C_BIN', '')          # the second program's command line (see README.md)
F = lambda k: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', k)
LONG_MM, PX_MM, UP = 90.0, 4, 4          # the picture's long side; pixels per mm it is traced at; upscaling for smooth edges
MIN_MM2 = 3.0                              # a patch smaller than this joins its neighbour

def posterize(img, n):
    h, w = img.shape[:2]; k = LONG_MM * PX_MM / max(h, w)
    img = cv2.resize(img, (round(w * k), round(h * k)), interpolation=cv2.INTER_AREA)
    img = cv2.bilateralFilter(img, 7, 40, 5)
    lab = cv2.cvtColor(img, cv2.COLOR_RGB2LAB).reshape(-1, 3).astype(np.float32)
    km = KMeans(n_clusters=n, n_init=4, random_state=7).fit(lab)
    labels = km.labels_.reshape(img.shape[:2])
    palette = cv2.cvtColor(km.cluster_centers_.reshape(1, n, 3).astype(np.uint8), cv2.COLOR_LAB2RGB).reshape(n, 3)
    small = int(MIN_MM2 * PX_MM ** 2)
    for _ in range(6):   # small patches take the nearest larger patch's colour
        bad = np.zeros(labels.shape, bool)
        for c in range(n):
            num, comp, stats, _ = cv2.connectedComponentsWithStats((labels == c).astype(np.uint8), connectivity=4)
            for i in range(1, num):
                if stats[i, cv2.CC_STAT_AREA] < small: bad |= comp == i
        if not bad.any(): break
        idx = ndimage.distance_transform_edt(bad, return_distances=False, return_indices=True)
        labels = labels[tuple(idx)]
    return labels, palette

def to_svg(labels, palette, path, stacked=False):
    """The picture's colours as shapes, grouped by colour as a tracer writes them, the commonest colour first
    (C sews in the drawing's order, so shapes mixed by size would have it change thread at every shape). Flat: each
    colour's own patches, side by side. Stacked: as a tracer's
    overlapping layers, the commonest colour first and whole, each next colour's shape running on under every
    colour painted after it."""
    h, w = labels.shape; big = cv2.resize(labels.astype(np.uint8), (w * UP, h * UP), interpolation=cv2.INTER_NEAREST)
    mm = 1.0 / (PX_MM * UP); shapes = []
    order = list(np.argsort(-np.bincount(labels.ravel(), minlength=len(palette))))
    for rank, c in enumerate(order if stacked else range(len(palette))):
        own = np.isin(big, order[rank:]) if stacked else (big == c)
        m = cv2.GaussianBlur(own.astype(np.float32), (0, 0), UP * 0.6) > 0.5
        contours, hier = cv2.findContours(m.astype(np.uint8), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
        if hier is None: continue
        for i, cnt in enumerate(contours):
            if hier[0][i][3] != -1: continue            # a hole: written with its outer ring
            rings = [cnt]; j = hier[0][i][2]
            while j != -1: rings.append(contours[j]); j = hier[0][j][0]
            d = []; area = cv2.contourArea(cnt) * mm * mm
            for r in rings:
                r = cv2.approxPolyDP(r, 1.2, True)
                if len(r) < 3: continue
                d.append('M' + ' L'.join(f'{p[0][0]*mm:.2f},{p[0][1]*mm:.2f}' for p in r) + ' Z')
            if d and area >= 0.5: shapes.append((rank if stacked else order.index(c), -area, '#%02x%02x%02x' % tuple(int(v) for v in palette[c]), ' '.join(d)))
    shapes.sort(key=lambda s: (s[0], s[1])); shapes = [(a, c, d) for _, a, c, d in shapes]
    W, H = w / PX_MM, h / PX_MM
    open(path, 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W:.2f}mm" height="{H:.2f}mm" viewBox="0 0 {W:.2f} {H:.2f}">\n' + '\n'.join(f'<path fill="{c}" fill-rule="evenodd" d="{d}"/>' for _, c, d in shapes) + '\n</svg>\n')
    return len(shapes)

def decode(dst):
    """A DST file's needle path: x, y in mm (y down), kind 0 stitch, 1 move; and the thread's index at each record."""
    data = open(dst, 'rb').read()[512:]; x = y = 0; colour = 0; out = []
    for i in range(0, len(data) - 2, 3):
        b0, b1, b2 = data[i], data[i + 1], data[i + 2]
        if b2 == 0xF3: break
        dx = (b0 & 1) - ((b0 >> 1) & 1) + 9 * ((b0 >> 2) & 1) - 9 * ((b0 >> 3) & 1) + 3 * (b1 & 1) - 3 * ((b1 >> 1) & 1) + 27 * ((b1 >> 2) & 1) - 27 * ((b1 >> 3) & 1) + 81 * ((b2 >> 2) & 1) - 81 * ((b2 >> 3) & 1)
        dy = ((b0 >> 7) & 1) - ((b0 >> 6) & 1) + 9 * ((b0 >> 5) & 1) - 9 * ((b0 >> 4) & 1) + 3 * ((b1 >> 7) & 1) - 3 * ((b1 >> 6) & 1) + 27 * ((b1 >> 5) & 1) - 27 * ((b1 >> 4) & 1) + 81 * ((b2 >> 5) & 1) - 81 * ((b2 >> 4) & 1)
        x += dx; y -= dy
        if b2 & 0xC0 == 0xC0: colour += 1; out.append((x / 10, y / 10, 1, colour)); continue
        out.append((x / 10, y / 10, 1 if b2 & 0x80 else 0, colour))
    return np.array(out, float)

def sewn(pes):
    info = subprocess.run([US, 'inspect', pes], capture_output=True, text=True).stdout
    threads = [tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) for h in re.findall(r'\d+\. [^\n]*?\(#([0-9a-fA-F]{6})\)', info)]
    g = lambda pat, cast=float: cast(re.search(pat, info).group(1)) if re.search(pat, info) else 0
    n = dict(stitches=g(r'(\d+) stitches,', int), changes=g(r'(\d+) colour changes', int), moves=g(r'travel\s+(\d+) moves', int), travel=g(r'moves without sewing, ([\d.]+) mm'), thick=g(r'thickest ([\d.]+) fills'))
    dst = pes[:-4] + '.dst'; subprocess.run([US, 'convert', '-o', dst, pes], capture_output=True)
    return decode(dst), threads, n

def top_colours(a, block_colour, W, H, K, off, c):
    """The picture as sewn: which of the picture's colours lies on top at each pixel (-1: bare)."""
    im = Image.new('I', (int(W * K), int(H * K)), -1); d = ImageDraw.Draw(im); wpx = max(1, round(0.4 * K))
    cx, cy = W / 2 + off[0] - c[0], H / 2 + off[1] - c[1]
    for p, q in zip(a, a[1:]):
        if q[2]: continue
        d.line([((p[0] + cx) * K, (p[1] + cy) * K), ((q[0] + cx) * K, (q[1] + cy) * K)], fill=int(block_colour[int(q[3])]), width=wpx)
    return np.array(im)

def block_colours(who, name, threads, palette, blocks):
    """The picture's colour of each thread, from one colour change to the next, by the colour the program itself
    gave it: each from what the program printed when it made the file (a PES file names only the machine's nearest colours). None when the count doesn't match the file's threads."""
    log = open(f'out/{name}-{who}.log').read(); pat = r'color \d+: #([0-9a-fA-F]{6})' if who == 'c' else r'\d+\. [^\n]*?\(#([0-9a-fA-F]{6})\), shown as'
    threads = [tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) for h in re.findall(pat, log)]
    if len(threads) != blocks: return None
    return np.array([np.abs(palette.astype(int) - np.array(t)).sum(1).argmin() for t in threads])

def likeness(a, block_colour, labels, palette):
    """How much of the picture shows the right thread on top, each thread counted as the colour its program gave
    it. The sewn picture is laid over the drawn one at the offset (within 1 mm) that agrees best."""
    H, W = labels.shape[0] / PX_MM, labels.shape[1] / PX_MM; K = PX_MM * 2
    target = cv2.resize(labels.astype(np.uint8), (int(W * K), int(H * K)), interpolation=cv2.INTER_NEAREST).astype(int)
    s = a[a[:, 2] == 0]; c = (s[:, :2].max(0) + s[:, :2].min(0)) / 2; best = (-1, None, None)
    for ox in np.arange(-1, 1.01, 0.5):
        for oy in np.arange(-1, 1.01, 0.5):
            top = top_colours(a, block_colour, W, H, K, (ox, oy), c)
            right = (top == target).mean()
            if right > best[0]: best = (right, (top == -1).mean(), top)
    return 100 * best[0], 100 * best[1], best[2]

def run(name, labels, palette, svg, shapes, colours, whole):
    """Both programs on one drawing, measured against `labels`, the drawing's top colour at each pixel."""
    Image.fromarray(palette[labels].astype(np.uint8)).save(f'out/{name}-flat.png')
    # A stacked trace draws its commonest colour whole at the bottom, and our program leaves that out as the
    # picture's background (SC-W0906). A photo has no background, so those cases sew it (`whole`), as C does.
    keep = ['--set', 'auto_ignore_background=false'] if whole else []
    r1 = subprocess.run([US, 'plan', svg, '--auto', '--style', 'photo', *keep, '-o', f'out/{name}-us.pes'], capture_output=True, text=True)
    r2 = subprocess.run([C_BIN, 'convert', svg, '-o', f'out/{name}-c.pes', '--hoop', '130x180'], capture_output=True, text=True)
    open(f'out/{name}-us.log', 'w').write(r1.stdout + r1.stderr); open(f'out/{name}-c.log', 'w').write(r2.stdout + r2.stderr)
    row = dict(name=name, colours=colours, shapes=shapes)
    for who in ('us', 'c'):
        pes = f'out/{name}-{who}.pes'
        if not os.path.exists(pes): row[who] = None; continue
        a, threads, nums = sewn(pes); bc = block_colours(who, name, threads, palette, int(a[:, 3].max()) + 1)
        if bc is None: print(name, who, 'thread colours do not match the file', file=sys.stderr); row[who] = None; continue
        right, bare, top = likeness(a, bc, labels, palette)
        pic = np.full(top.shape + (3,), (246, 243, 236), np.uint8); pic[top >= 0] = palette[top[top >= 0]]
        Image.fromarray(pic).save(f'out/{name}-{who}-top.png')
        if who == 'c':  # C's own count: a PES file's header holds no more than 255 threads, and C's files go past it
            nums['changes'] = len(re.findall(r'color \d+: #', open(f'out/{name}-c.log').read())) - 1
        nums.update(right=right, bare=bare); row[who] = nums
    return row

def case(name, img, n, stacked=False):
    """A photo cut to `n` colours by this script and drawn flat or stacked."""
    labels, palette = posterize(img, n); name = name + ('-stacked' if stacked else ''); svg = f'svg/{name}.svg'
    return run(name, labels, palette, svg, to_svg(labels, palette, svg, stacked), n, stacked)

TRACER = os.environ.get('TRACER_BIN', '')    # tracer T's command line (see README.md)

def traced_labels(name):
    """What a traced drawing paints: its top colour at each pixel, its colours, and how many shapes it has."""
    fills = [tuple(int(c[i:i + 2], 16) for i in (0, 2, 4)) for c in re.findall(r'fill="#([0-9A-Fa-f]{6})"', open(f'traced/{name}.svg').read())]
    palette = np.array(sorted(set(fills))); rgb = np.array(Image.open(f'traced/{name}-px.png').convert('RGB')).astype(int)
    return np.abs(rgb[:, :, None, :] - palette[None, None]).sum(3).argmin(2), palette, len(fills)

def traced(photo, n, method, speckle=8):
    """A photo traced by tracer T, version 1.0.0 (MIT OR Apache-2.0) into `n` colours, `method` stacked or cutout, at its
    defaults but for the speck size. Both methods draw a whole-picture shape at the bottom, which our program
    leaves out as background by default (`out/rows-traced-cutout-default-background.json` has that run): here it is sewn. What the drawing paints is read back from a browser's picture of it."""
    name = f'{photo}-{n}-traced-{method}'; raw = f'traced/{name}.svg'; svg = f'svg/{name}.svg'
    if not os.path.exists(f'traced/{photo}.png'):  # the photo itself, 360 px wide: 90 mm at 4 px to the mm
        img = next(i for m, i, _ in sources() if m.rsplit('-', 1)[0] == photo); im = Image.fromarray(np.asarray(img)[..., :3])
        im.resize((90 * PX_MM, round(im.height * 90 * PX_MM / im.width)), Image.LANCZOS).save(f'traced/{photo}.png')
    subprocess.run([TRACER, f'traced/{photo}.png', raw, '--hierarchical', method, '--max-colors', str(n), '-f', str(speckle)], check=True, capture_output=True)
    text = open(raw).read(); w, h = (int(v) for v in re.search(r'<svg[^>]*width="(\d+)" height="(\d+)"', text).groups())
    head = lambda extra: re.sub(r'<svg[^>]*>', f'<svg version="1.1" xmlns="http://www.w3.org/2000/svg" {extra} viewBox="0 0 {w} {h}">', text, count=1)
    open(svg, 'w').write(head(f'width="{w / PX_MM:.2f}mm" height="{h / PX_MM:.2f}mm"'))
    open(f'traced/{name}-px.svg', 'w').write(head(f'width="{w}" height="{h}" shape-rendering="crispEdges"'))
    from playwright.sync_api import sync_playwright
    with sync_playwright() as p:
        b = p.chromium.launch(); pg = b.new_page(viewport=dict(width=w, height=h), device_scale_factor=1)
        pg.goto('file://' + os.path.abspath(f'traced/{name}-px.svg')); pg.screenshot(path=f'traced/{name}-px.png', clip=dict(x=0, y=0, width=w, height=h)); b.close()
    labels, palette, shapes = traced_labels(name)
    return run(name, labels, palette, svg, shapes, len(palette), True)

def sources():
    import skimage.data as sd
    from sklearn.datasets import load_sample_images
    sk = load_sample_images(); china, flower = sk.images
    return [('cat-4', np.array(sd.chelsea())[..., :3], 4), ('cat-8', sd.chelsea(), 8), ('coffee-6', sd.coffee(), 6), ('coffee-10', sd.coffee(), 10),
            ('rocket-5', sd.rocket(), 5), ('motorcycle-7', np.array(Image.open(os.path.join(os.path.dirname(sd.__file__), 'motorcycle_left.png')).convert('RGB')), 7), ('temple-8', china, 8),
            ('flower-4', flower, 4), ('flower-10', flower, 10)]

def table(rows):
    print('picture\tshapes\tright thread on top %: ours / C\tbare %: ours / C\tstitches\tthread changes\tthreads to cut (moves)\ttravel mm\tthickest')
    for r in rows:
        u, z = r['us'], r['c']
        f = lambda k, fmt='{}': ' / '.join(fmt.format(x[k]) if x else 'failed' for x in (u, z))
        print(f"{r['name']}\t{r['shapes']}\t{f('right','{:.1f}')}\t{f('bare','{:.1f}')}\t{f('stitches')}\t{f('changes')}\t{f('moves')}\t{f('travel','{:.0f}')}\t{f('thick','{:.2f}')}")

if __name__ == '__main__':
    import json
    for d in ('out', 'svg', 'traced', 'pics'): os.makedirs(d, exist_ok=True)
    if 'traced' in sys.argv:
        method = 'cutout' if 'cutout' in sys.argv else 'stacked'
        rows = [traced(n.rsplit('-', 1)[0], k, method) for n, _, k in sources() if len(sys.argv) < 4 or n in sys.argv]
        json.dump(rows, open(f'out/rows-traced-{method}' + ('.json' if len(sys.argv) < 4 else '-part.json'), 'w'), indent=1); table(rows); sys.exit()
    stacked = 'stacked' in sys.argv; want = [a for a in sys.argv[1:] if a != 'stacked']
    rows = [case(n, img, k, stacked) for n, img, k in sources() if not want or n in want]
    json.dump(rows, open(('out/rows-stacked' if stacked else 'out/rows') + ('.json' if not want else '-part.json'), 'w'), indent=1); table(rows)
