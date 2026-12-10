"""Thread against the letter's outline, without sewing: how much of the letter is bare, how far thread sticks
out past its edge, and how many needle holes fall in a square millimetre. Reads the probe's dump files."""
import json, sys, glob, os
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

PX = 40           # pixels per millimetre
THREAD = 0.4      # mm, a 40 wt thread lying flat
PAD = 2.0         # mm around the letter

def load(path):
    d = json.load(open(path))
    return d['outlines'], d['stitches']

def masks(outlines, stitches, box):
    x0, y0, w, h = box
    to = lambda p: ((p[0] - x0) * PX, (p[1] - y0) * PX)
    inside = Image.new('1', (w, h), 0)
    for ring in outlines:  # even-odd: a ring inside another is a hole
        layer = Image.new('1', (w, h), 0)
        ImageDraw.Draw(layer).polygon([to(p) for p in ring], fill=1)
        inside = Image.fromarray(np.logical_xor(np.array(inside), np.array(layer)))
    thread = Image.new('1', (w, h), 0)
    draw = ImageDraw.Draw(thread)
    r = THREAD * PX / 2
    for a, b in zip(stitches, stitches[1:]):
        if b[2]:
            continue
        pa, pb = to(a), to(b)
        draw.line([pa, pb], fill=1, width=int(THREAD * PX))
        for p in (pa, pb):
            draw.ellipse([p[0] - r, p[1] - r, p[0] + r, p[1] + r], fill=1)
    return np.array(inside, bool), np.array(thread, bool)

def holes_per_mm2(stitches):
    pts = np.array([[s[0], s[1]] for s in stitches if not s[2]])
    best = 0
    for ox in (0, .25, .5, .75):
        for oy in (0, .25, .5, .75):
            cells = np.floor(pts + [ox, oy]).astype(int)
            _, counts = np.unique(cells, axis=0, return_counts=True)
            best = max(best, counts.max())
    return int(best)

def measure(a_path, g_path, out_png=None):
    rows = []
    oa, sa = load(a_path); og, sg = load(g_path)
    xs = [p[0] for r in oa for p in r] + [s[0] for s in sa + sg]
    ys = [p[1] for r in oa for p in r] + [s[1] for s in sa + sg]
    x0, y0 = min(xs) - PAD, min(ys) - PAD
    w, h = int((max(xs) - x0 + PAD) * PX), int((max(ys) - y0 + PAD) * PX)
    pictures = []
    for label, outlines, stitches in (('today', oa, sa), ('new', og, sg)):
        inside, thread = masks(outlines, stitches, (x0, y0, w, h))
        area = inside.sum() / PX**2
        bare = inside & ~thread
        # the widest bare spot: the largest disc inside the letter that no thread touches
        widest = 2 * (ndimage.distance_transform_edt(~thread) * inside).max() / PX
        beyond = ndimage.distance_transform_edt(~inside) / PX
        out = thread & ~inside
        farthest = (beyond * out).max()
        over = (out & (beyond > 0.5)).sum() / PX**2   # thread more than 0.5 mm past the edge
        rows.append(dict(which=label, stitches=sum(1 for s in stitches if not s[2]), area=area, bare_pct=100 * bare.sum() / inside.sum(),
                         widest_bare=widest, farthest=farthest, over_half=over, holes=holes_per_mm2(stitches)))
        img = np.full((h, w, 3), 255, np.uint8)
        img[inside] = (225, 225, 225)
        img[thread] = (60, 60, 60)
        img[bare] = (40, 110, 220)               # letter left bare: blue
        img[out & (beyond > 0.5)] = (215, 60, 40)  # thread more than 0.5 mm past the edge: red
        pictures.append(Image.fromarray(img))
    if out_png:
        both = Image.new('RGB', (2 * w + 20, h), 'white')
        both.paste(pictures[0], (0, 0)); both.paste(pictures[1], (w + 20, 0))
        both.save(out_png)
    return rows

if __name__ == '__main__':
    d = sys.argv[1]
    print('letter\twhich\tstitches\tbare %\twidest bare mm\tfarthest past edge mm\tmm2 >0.5 past\tholes/mm2')
    for a in sorted(glob.glob(f'{d}/dump-*-M.json')):
        name = os.path.basename(a)[5:-7]
        for r in measure(a, a.replace('-M.json', '-G.json'), f'{d}/cover-{name}.png'):
            print(f"{name}\t{r['which']}\t{r['stitches']}\t{r['bare_pct']:.1f}\t{r['widest_bare']:.2f}\t{r['farthest']:.2f}\t{r['over_half']:.2f}\t{r['holes']}")
