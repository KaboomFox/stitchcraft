"""python3 -I crop.py OUT.png PX_PER_MM LABEL,LABEL NAME-SIZE:x0,y0,w,h ...   crops in mm of each label's plan (from its box's corner), thread drawn .4 wide with an edge"""
import sys
sys.dont_write_bytecode = True; sys.path.insert(0, '/home/claude/work/notes/threads-work')
from run import *
from PIL import ImageFont
def sh(c, f): return tuple(int(max(0, min(255, v * f))) for v in c)
def dst(b):
    if not os.path.exists(b + '.dst'): subprocess.run([READER, 'convert', '-o', b + '.dst', b + '.pes'], capture_output=True)
def crop(b, r, k):
    dst(b); a, R, cols = load(b); s = a[a[:, 2] == 0]; lo = s[:, :2].min(0); x0, y0, w, h = r; k2 = k * 2
    im = Image.new('RGB', (int(w * k2), int(h * k2)), '#e9e6df'); d = ImageDraw.Draw(im); P = lambda p: ((p[0] - lo[0] - x0) * k2, (p[1] - lo[1] - y0) * k2)
    runs = {j: i for i, j in jump_runs(a)}
    for i in range(1, len(a)):
        c = cols[min(int(a[i, 3]), len(cols) - 1)]
        if a[i, 2]:
            if i + 1 in runs: d.line([P(a[runs[i + 1] - 1]), P(a[i])], fill=sh(c, .5), width=int(k2 * .42)); d.line([P(a[runs[i + 1] - 1]), P(a[i])], fill=c, width=int(k2 * .25))
            continue
        p, q = P(a[i - 1]), P(a[i]); v = a[i, :2] - a[i - 1, :2]; f = .95 + .1 * abs(np.sin(np.arctan2(v[1], v[0]) + .6))
        d.line([p, q], fill=sh(c, .72 * f) if sum(c) > 150 else (70, 70, 80), width=int(k2 * .42)); d.line([p, q], fill=sh(c, f), width=int(k2 * .32))
    return im.resize((int(w * k), int(h * k)), Image.LANCZOS)
if __name__ == '__main__':
    out, k, L = sys.argv[1], float(sys.argv[2]), sys.argv[3].split(','); rows = []
    for spec in sys.argv[4:]:
        n, r = spec.split(':'); r = [float(v) for v in r.split(',')]; rows.append((n, [crop(f'{H}/lk/sewn/{l}/{n}' if os.path.exists(f'{H}/lk/sewn/{l}/{n}.pes') else f'{H}/sewn/{l}/{n}', r, k) for l in L]))
    W = max(sum(i.width + 8 for i in x) for _, x in rows); im = Image.new('RGB', (W, sum(x[0].height + 20 for _, x in rows)), 'white'); d = ImageDraw.Draw(im); y = 0
    for n, x in rows:
        X = 0
        for l, i in zip(L, x): d.text((X + 3, y + 4), f'{n} {l}', fill='black'); im.paste(i, (X, y + 20)); X += i.width + 8
        y += x[0].height + 20
    im.save(out); print(im.size)
