"""Whether a typed text's bare-cloth rise is its file frame moving (round 4). python3 -I bare_frame.py NAME DUMP_A DUMP_B LABEL_A
Draws each dump's sewn stitches as the scorer does (0.4 mm wide, 8 cells per mm, the shift of LABEL_A's row), in the
machine file's frame (centred on the stitches' box, positions rounded to 0.1 mm), and B also in A's frame (B moved so
its first letter lies where A's does). Prints the bare % of the drawing's painted cells for each."""
import json, sys
import numpy as np
from PIL import Image, ImageDraw
QL = '/home/claude/work/notes/quality-loop-work/sets/text'; K = 8
name, da, db, la = sys.argv[1:5]
painted = np.array(Image.open(f'{QL}/design/png/{name}-8.png').convert('RGBA'))[:, :, 3] >= 128
shift = json.load(open(f'{QL}/design-{la}/rows/{name}.json'))['main']['shift']

def frame(d):
    xs = [v for s in d['sewn'] for v in (s[4], s[6])]; ys = [v for s in d['sewn'] for v in (s[5], s[7])]
    return ((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2)

def corner(d):
    g = [s for s in d['sewn'] if d['elements'][s[1]] == 'glyph-0' and s[2] == 'Top']
    return (min(min(s[4], s[6]) for s in g), min(min(s[5], s[7]) for s in g))

def bare(d, centre):
    H, W = painted.shape; im = Image.new('L', (W, H), 0); dr = ImageDraw.Draw(im); w = max(1, round(0.4 * K))
    r = lambda v, c: round((v - c) * 10) / 10
    prev = None
    for s in d['sewn']:
        p = (r(s[4], centre[0]), r(s[5], centre[1])); q = (r(s[6], centre[0]), r(s[7], centre[1]))
        dr.line([((p[0] + shift[0]) * K, (p[1] + shift[1]) * K), ((q[0] + shift[0]) * K, (q[1] + shift[1]) * K)], fill=1, width=w)
    top = np.array(im) > 0
    return 100 * (painted & ~top).sum() / painted.sum()

A, B = json.load(open(da)), json.load(open(db))
ca, cb = frame(A), frame(B)
# B laid on A: the offset most of the first letter's needle points share (the letter's rows are sewn alike)
import collections
ga = [(s[6], s[7]) for s in A['sewn'] if A['elements'][s[1]] == 'glyph-0'][:300]
gb = [(s[6], s[7]) for s in B['sewn'] if B['elements'][s[1]] == 'glyph-0'][:300]
moved = collections.Counter((round(a[0] - b[0], 3), round(a[1] - b[1], 3)) for a in ga for b in gb).most_common(1)[0][0]
ka, kb = (0.0, 0.0), (-moved[0], -moved[1])
cb_in_a = (ca[0] - moved[0], ca[1] - moved[1])
print(f"{name}: B laid on A by {moved} mm; frame centre B in A's place minus A's: ({cb[0] + moved[0] - ca[0]:.3f}, {cb[1] + moved[1] - ca[1]:.3f}) mm")
print(f"  bare %: A {bare(A, ca):.2f}; B in its own frame {bare(B, cb):.2f}; B in A's frame {bare(B, cb_in_a):.2f}")

# The cells B (in A's frame) leaves bare that A covers, drawn: windows of 3 mm where most lie, A | B, 60 px per mm.
def top_of(d, centre):
    H, W = painted.shape; im = Image.new('L', (W, H), 0); dr = ImageDraw.Draw(im); w = max(1, round(0.4 * K))
    r = lambda v, c: round((v - c) * 10) / 10
    for s in d['sewn']:
        p = (r(s[4], centre[0]), r(s[5], centre[1])); q = (r(s[6], centre[0]), r(s[7], centre[1]))
        dr.line([((p[0] + shift[0]) * K, (p[1] + shift[1]) * K), ((q[0] + shift[0]) * K, (q[1] + shift[1]) * K)], fill=1, width=w)
    return np.array(im) > 0
if len(sys.argv) > 5:
    out = sys.argv[5]; mm = float(sys.argv[6]) if len(sys.argv) > 6 else 3.0; S = int(sys.argv[7]) if len(sys.argv) > 7 else 60; w = int(mm * K)
    ta, tb = top_of(A, ca), top_of(B, cb_in_a)
    ba, bb = painted & ~ta, painted & ~tb
    new = bb & ~ba
    print(f"  newly bare in B (A's frame) {new.sum() / K / K:.2f} mm2, newly covered {(ba & ~bb).sum() / K / K:.2f} mm2")
    c = np.cumsum(np.cumsum(np.pad(new.astype(int), ((1, 0), (1, 0))), 0), 1)
    sc = (c[w:, w:] - c[:-w, w:] - c[w:, :-w] + c[:-w, :-w]).astype(float); wins = []
    for _ in range(3):
        y, x = np.unravel_index(np.argmax(sc), sc.shape)
        if sc[y, x] <= 0: break
        wins.append((x, y, int(sc[y, x]))); sc[max(0, y - w):y + w, max(0, x - w):x + w] = -1
    rows = []
    for x0, y0, n in wins:
        pair = []
        for lab, d, cen, bare_, other in (('A', A, ca, ba, bb), ('B', B, cb_in_a, bb, ba)):
            im = Image.new('RGB', (w * S // K, w * S // K), (255, 255, 255)); dr = ImageDraw.Draw(im)
            for yy in range(y0, y0 + w):
                for xx in range(x0, x0 + w):
                    if yy < painted.shape[0] and xx < painted.shape[1] and painted[yy, xx]:
                        col = (225, 228, 240)
                        if bare_[yy, xx]: col = (150, 150, 150) if other[yy, xx] else (230, 40, 40)
                        dr.rectangle(((xx - x0) * S / K, (yy - y0) * S / K, (xx - x0 + 1) * S / K - 1, (yy - y0 + 1) * S / K - 1), fill=col)
            f = lambda x, y: (((x - cen[0] + shift[0]) * K - x0) * S / K, ((y - cen[1] + shift[1]) * K - y0) * S / K)
            for s in d['sewn']:
                col = (0, 0, 0) if s[2] == 'Lock' else (20, 40, 160)
                dr.line([f(s[4], s[5]), f(s[6], s[7])], fill=col, width=2)
                x, y = f(s[6], s[7]); dr.ellipse((x - 2, y - 2, x + 2, y + 2), fill=(0, 140, 220))
            dr.text((3, 2), f"{name} {lab} at ({x0 / K:.1f}, {y0 / K:.1f}) mm: {n} cells", fill=(0, 0, 0))
            pair.append(im)
        rows.append(pair)
    pw = rows[0][0].width; sheet = Image.new('RGB', (2 * pw + 10, len(rows) * (pw + 10)), (255, 255, 255))
    for i, pair in enumerate(rows):
        for j, im in enumerate(pair): sheet.paste(im, (j * (pw + 10), i * (pw + 10)))
    sheet.save(out); print(' ', out, [(round(x / K, 1), round(y / K, 1), n) for x, y, n in wins])
