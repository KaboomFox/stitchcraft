"""Jump threads within a colour, and how much of each lies uncovered once the design is sewn.

A machine that cuts only at a colour change leaves every jump within a colour on the cloth. For each such jump
(a run of moves between two sewn stitches of the same thread block, the move from the hoop's middle to the first
stitch left out) its straight line is sampled every 0.1 mm; a sample is covered when a stitch sewn AFTER the jump
lies on it (a stitch covers 0.4 mm, as the scorer draws it). Anything else is uncovered: over cloth, or on top of
thread sewn before the jump. Read in the file's own frame (no page needed: nothing here depends on the drawing).

  python3 -I jumps.py FILE.dst ...            one line per file
  import jumps; jumps.measure(decode(dst))     {'n', 'visible', 'longest', 'sum', 'jumps': [(len, uncovered)]}
"""
import sys
import numpy as np
from PIL import Image, ImageDraw

K = 10          # px per mm
STEP = 0.1      # sampling step along a jump, mm
VISIBLE = 1.0   # a jump counts as visible when this much of it, or more, lies uncovered


def decode(dst):
    """A DST file's needle path: x, y in mm (y down), kind 0 stitch, 1 move; the thread block of each record."""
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


def jump_runs(a):
    """(i, j) for each run of moves a[i:j] within one thread block, between two sewn stitches."""
    out = []; i = 1; sewn_yet = len(a) and a[0, 2] == 0
    while i < len(a):
        if a[i, 2] == 1:
            j = i
            while j < len(a) and a[j, 2] == 1: j += 1
            if sewn_yet and j < len(a) and a[j - 1, 3] == a[i - 1, 3] and a[j, 3] == a[i - 1, 3]:
                out.append((i, j))
            i = j
        else: sewn_yet = True; i += 1
    return out


def measure(a):
    st = a[a[:, 2] == 0]
    x0, y0 = st[:, 0].min() - 2, st[:, 1].min() - 2
    W = int((st[:, 0].max() - x0 + 2) * K) + 1; H = int((st[:, 1].max() - y0 + 2) * K) + 1
    last = Image.new('I', (W, H), -1); d = ImageDraw.Draw(last); w = max(1, round(0.4 * K))
    for i in range(1, len(a)):
        if a[i, 2]: continue
        p, q = a[i - 1], a[i]
        d.line([((p[0] - x0) * K, (p[1] - y0) * K), ((q[0] - x0) * K, (q[1] - y0) * K)], fill=i, width=w)
    last = np.array(last); jumps = []
    for i, j in jump_runs(a):
        p, q = a[i - 1, :2], a[j - 1, :2]; L = float(np.hypot(*(q - p)))
        if L < STEP: continue
        n = max(1, int(L / STEP)); t = (np.arange(n) + 0.5) / n
        x = ((p[0] + (q[0] - p[0]) * t - x0) * K).astype(int); y = ((p[1] + (q[1] - p[1]) * t - y0) * K).astype(int)
        inside = (x >= 0) & (x < W) & (y >= 0) & (y < H)
        cov = np.zeros(n, bool); cov[inside] = last[y[inside], x[inside]] > j - 1
        jumps.append((round(L, 2), round(float((~cov).sum() * L / n), 2), int(i), int(a[i - 1, 3])))
    un = [u for _, u, _, _ in jumps]
    return dict(n=len(jumps), visible=sum(u >= VISIBLE for u in un), longest=max(un, default=0.0),
                sum=round(sum(un), 1), length_sum=round(sum(L for L, _, _, _ in jumps), 1), jumps=jumps)


if __name__ == '__main__':
    for f in sys.argv[1:]:
        m = measure(decode(f))
        print(f"{f}\tjumps {m['n']}\tvisible {m['visible']}\tlongest uncovered {m['longest']:.1f}\tsum uncovered {m['sum']:.1f}\tsum length {m['length_sum']:.1f}")
