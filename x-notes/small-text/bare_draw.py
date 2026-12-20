"""Bare cloth of 2 builds on a design typed text, drawn over the stitches (round 4; never `unseen`).

python3 -I bare_draw.py NAME LABEL_A LABEL_B OUT.png [WINDOWS] [MM]
Reads the scorer's own files of text/design-LABEL: sewn/NAME-main-top.npy (which thread lies on top at each cell of
1/8 mm, -1 bare, as the scorer drew it: stitches 0.4 mm wide, laid on the drawing by its `shift`), sewn/NAME-main-0.dst
and rows/NAME.json (the shift). The drawing's painted cells are its PNG's (png/NAME-8.png, alpha >= 128). A cell is
uncovered where painted and bare. Picks the WINDOWS (default 2) squares of MM (default 4) mm where B leaves the most
cells bare that A covers, and draws each: A | B, at 60 px per mm: the drawing light, each stitch a thin dark line (jumps
orange), the cells bare in both grey, bare only in this build red, (in B) covered only in B green.
Prints the counts, all over the text: bare in A, in B, newly bare in B, newly covered in B, and the shifts."""
import json, sys
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, '/home/claude/work/notes/x-photos-work')
import photos
QL = '/home/claude/work/notes/quality-loop-work/sets/text'
K, S = 8, 60


def load(name, label):
    D = f'{QL}/design-{label}'
    top = np.load(f'{D}/sewn/{name}-main-top.npy')
    row = json.load(open(f'{D}/rows/{name}.json'))['main']
    a = photos.decode(f'{D}/sewn/{name}-main-0.dst')
    return top, a, row['shift'], row


def main():
    name, la, lb, out = sys.argv[1:5]
    nwin = int(sys.argv[5]) if len(sys.argv) > 5 else 2; mm = float(sys.argv[6]) if len(sys.argv) > 6 else 4.0
    alpha = np.array(Image.open(f'{QL}/design/png/{name}-8.png').convert('RGBA'))[:, :, 3]
    painted = alpha >= 128
    ta, aa, sa, ra = load(name, la); tb, ab, sb, rb = load(name, lb)
    H, W = painted.shape
    ta, tb = ta[:H, :W], tb[:H, :W]
    bare_a, bare_b = painted & (ta < 0), painted & (tb < 0)
    new_b, cov_b = bare_b & ~bare_a, bare_a & ~bare_b
    print(f"{name}: painted {painted.sum() / K / K:.1f} mm2; bare {la} {bare_a.sum() / K / K:.2f} mm2 ({100 * bare_a.sum() / painted.sum():.2f} %), "
          f"{lb} {bare_b.sum() / K / K:.2f} ({100 * bare_b.sum() / painted.sum():.2f} %); newly bare in {lb} {new_b.sum() / K / K:.2f} mm2, newly covered "
          f"{cov_b.sum() / K / K:.2f}; shift {la} {sa} {lb} {sb}; scorer bare {ra['bare']:.2f} -> {rb['bare']:.2f}")
    w = int(mm * K)
    c = np.cumsum(np.cumsum(np.pad(new_b.astype(int), ((1, 0), (1, 0))), 0), 1)
    score = c[w:, w:] - c[:-w, w:] - c[w:, :-w] + c[:-w, :-w]
    wins = []
    sc = score.astype(float)
    for _ in range(nwin):
        y, x = np.unravel_index(np.argmax(sc), sc.shape)
        if sc[y, x] <= 0: break
        wins.append((x, y, int(sc[y, x]))); sc[max(0, y - w):y + w, max(0, x - w):x + w] = -1
    panels = []
    for x0, y0, n in wins:
        row = []
        for lab, top, a, sh, bare, other in ((la, ta, aa, sa, bare_a, bare_b), (lb, tb, ab, sb, bare_b, bare_a)):
            im = Image.new('RGB', (w * S // K, w * S // K), (255, 255, 255)); d = ImageDraw.Draw(im)
            for yy in range(y0, min(H, y0 + w)):
                for xx in range(x0, min(W, x0 + w)):
                    px = ((xx - x0) * S / K, (yy - y0) * S / K, (xx - x0 + 1) * S / K - 1, (yy - y0 + 1) * S / K - 1)
                    if painted[yy, xx]:
                        col = (225, 228, 240)
                        if bare[yy, xx]: col = (150, 150, 150) if other[yy, xx] else (230, 40, 40)
                        elif other[yy, xx] and lab == lb: col = (60, 190, 90)
                        d.rectangle(px, fill=col)
            f = lambda p: (((p[0] + sh[0]) * K - x0) * S / K, ((p[1] + sh[1]) * K - y0) * S / K)
            for p, q in zip(a, a[1:]):
                if q[2]: d.line([f(p), f(q)], fill=(240, 150, 40), width=1)
                else: d.line([f(p), f(q)], fill=(20, 30, 60), width=2)
            d.rectangle((0, 0, 260, 16), fill=(255, 255, 255)); d.text((3, 2), f"{name} {lab} @({x0 / K:.1f},{y0 / K:.1f}) mm, {n} new cells", fill=(0, 0, 0))
            row.append(im)
        panels.append(row)
    if not panels: print('no newly bare cell'); return
    pw = panels[0][0].width; sheet = Image.new('RGB', (2 * pw + 10, len(panels) * (pw + 10)), (255, 255, 255))
    for i, row in enumerate(panels):
        for j, im in enumerate(row): sheet.paste(im, (j * (pw + 10), i * (pw + 10)))
    sheet.save(out); print(out, [(round(x / K, 1), round(y / K, 1), n) for x, y, n in wins])


if __name__ == '__main__':
    main()
