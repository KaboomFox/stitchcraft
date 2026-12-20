"""The thickest window's thread by kind of stitch of the glyph's own top: python3 -I roles2.py BIN LABEL IDX... [--env K=V]
As cause_split.py, but each 'Top' stitch is split by its shape: 'row' (within 10 degrees of along x), 'turn' (not along,
0.6 mm or shorter: the step to the next row) and 'travel' (not along, longer: travel between sections or stretches)."""
import json, math, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import cause_split as CSP
a = sys.argv[1:]; binp, label = a[0], a[1]; a = a[2:]; env, idx = {}, []
while a:
    x = a.pop(0)
    if x == '--env': k, v = a.pop(0).split('=', 1); env[k] = v
    else: idx.append(int(x))
od = f'{HERE}/out/{label}'; os.makedirs(od, exist_ok=True)
for i in idx:
    m = CSP.ROWS[i]; dump = f'{od}/{i:04d}.dump.json'
    subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(CSP.CORPUS, m['font']), '--height', str(m['h']), '-o', f'{od}/{i:04d}.dst'],
                   env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env), capture_output=True)
    d = json.load(open(dump))
    for q in d['sewn']:
        if q[2] == 'Top':
            dx, dy = q[6] - q[4], q[7] - q[5]; L = math.hypot(dx, dy)
            along = L > 0 and abs(dy) <= math.sin(math.radians(10)) * L
            q[2] = 'row' if along else ('turn' if L <= 0.6 else 'travel')
    gs = CSP.analyse(d); g = max(gs, key=lambda g: g['max'])
    print(f"{i} {m['font'].split('/')[-1]} {m['h']} {m['text']} {label}: thickest window {g['max']:.2f} at ({g['at'][0]:.1f},{g['at'][1]:.1f}) roles {g['roles']}")
