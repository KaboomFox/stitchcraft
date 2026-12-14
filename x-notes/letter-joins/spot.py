"""Draw the stitches round a design picture's thickest spot, each element in its own colour:
python3 -I spot.py BIN NAME OUT.png [R] [--env K=V]. Typed pictures are sewn by `stitch lettering`."""
import json, os, subprocess, sys
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes as C

a = sys.argv[1:]
env = {}
while '--env' in a:
    i = a.index('--env'); k, v = a[i + 1].split('=', 1); env[k] = v; del a[i:i + 2]
binp, name, out = a[0], a[1], a[2]
R = float(a[3]) if len(a) > 3 else 3.0
m = next(m for k, m in C.pictures([name]))
kind = next(k for k, m in C.pictures([name]))
tmp = out + '.json'
C.sew(binp, kind, m, [], env, tmp, out + '.pes')
d = json.load(open(tmp)); os.remove(tmp); os.remove(out + '.pes')
ax, ay = d['engine']['at']
print(name, 'thickest', round(d['engine']['fills'], 2), 'at', round(ax, 1), round(ay, 1))
print(' stack', [(d['elements'][l[1]] if l[1] is not None else None, round(l[2], 2), round(l[3], 2)) for l in d['engine']['stack']])
fig, p = plt.subplots(figsize=(8, 8))
cmap = plt.get_cmap('tab10')
seen = {}
for s in d['sewn']:
    if max(abs(s[4] - ax), abs(s[6] - ax)) < R + 3 and max(abs(s[5] - ay), abs(s[7] - ay)) < R + 3:
        el = s[1]
        if el not in seen: seen[el] = len(seen)
        ls = '-' if s[2] == 'Top' else ':'
        p.plot([s[4], s[6]], [s[5], s[7]], ls, color=cmap(seen[el] % 10), lw=0.7, alpha=0.8)
for el, k in seen.items():
    p.plot([], [], color=cmap(k % 10), label=d['elements'][el] if el is not None else 'none')
p.add_patch(plt.Rectangle((ax - 0.5, ay - 0.5), 1, 1, fill=False, ec='orange', lw=2))
p.set_xlim(ax - R, ax + R); p.set_ylim(ay + R, ay - R); p.set_aspect('equal'); p.legend(fontsize=7, loc='lower right')
p.set_title(f"{name}: thickest {d['engine']['fills']:.2f} fills (window in orange); dotted: not top")
fig.savefig(out, dpi=90)
