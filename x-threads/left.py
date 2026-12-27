"""python3 left.py LABEL SETS SIZE : what the thread still seen over another colour is: by whose thread (the largest area's, an earlier or later one), how long"""
import sys; sys.argv, A = ['x'], sys.argv[1:]; sys.path.insert(0, '/home/claude/work/notes/threads-work')
from run import *
tot = {}
for s in A[1].split(','):
    for f in material(s):
        b = f'{H}/sewn/{A[0]}/{name(f)}-{A[2]}'
        if not os.path.exists(b + '.dst'): continue
        a, R, cols = load(b); box = boxof(a); u = raster(a, box); blk = np.minimum(a[:, 3].astype(int), len(cols) - 1); x0, y0, W, Hh = box
        area = np.bincount(blk[u[u >= 0]], minlength=len(cols)); big = area.argmax(); out = []
        for i, j in jump_runs(a):
            p, q = a[i - 1, :2], a[j - 1, :2]; L = float(np.hypot(*(q - p)))
            if L < .3: continue
            m = max(1, int(L / .1)); t = (np.arange(m) + .5) / m; x = ((p[0] + (q[0] - p[0]) * t - x0) * K).astype(int); y = ((p[1] + (q[1] - p[1]) * t - y0) * K).astype(int)
            v = u[y, x]; me = blk[i - 1]; on = (v >= 0) & (v <= j - 1); de = [tuple(cols[blk[k]]) != tuple(cols[me]) for k in v[on]]; o = sum(de) * L / m
            if o < .3: continue
            k = 'the largest area' if tuple(cols[me]) == tuple(cols[big]) else 'before it' if me < big else 'after it'; c = tot.setdefault(k, [0, 0.]); c[0] += 1; c[1] += o; out.append((round(o, 1), k[:9], round(L)))
        if len(A) > 3: print(name(f), sorted(out)[::-1][:8])
print(tot)
