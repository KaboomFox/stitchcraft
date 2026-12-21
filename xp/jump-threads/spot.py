"""Layers at a spot: which runs (stitches between two moves) pass within R mm of (x, y), in sewing order.
python3 -I spot.py FILE.dst X Y [R]"""
import sys; sys.path.insert(0, '/home/claude/work/notes/jump-threads-work')
import numpy as np, jumps
f, x, y = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]); R = float(sys.argv[4]) if len(sys.argv) > 4 else 0.5
a = jumps.decode(f); run = 0; out = {}
def near(p, q):
    d = q - p; L = d @ d; t = 0 if L == 0 else np.clip(((np.array([x, y]) - p) @ d) / L, 0, 1)
    return np.hypot(*(p + t * d - [x, y])) <= R
for i in range(1, len(a)):
    if a[i, 2]: 
        if not a[i-1, 2]: run += 1
        continue
    if near(a[i-1, :2], a[i, :2]):
        o = out.setdefault(run, dict(block=int(a[i, 3]), n=0, first=i, L=[]))
        o['n'] += 1; o['L'].append(round(float(np.hypot(*(a[i, :2] - a[i-1, :2]))), 2))
for r, o in out.items(): print(f"run {r:4d} block {o['block']} stitches near {o['n']:3d} from record {o['first']} lengths {o['L'][:8]}")
