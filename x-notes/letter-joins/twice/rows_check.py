"""Rows of a square fill: python3 -I rows_check.py BIN [SIZES]. ATTRS and ENV (K=V,K=V) as for retrace.py. For each
square: how many of its rows are sewn not at all, once, twice or more (a stitch along the row covering most of it),
the top thread over one layer, and the thickest spot."""
import collections, json, math, os, subprocess, sys
B = sys.argv[1]
sizes = [float(x) for x in sys.argv[2:]] or [1.0, 1.3, 2.0, 3.0, 5.0]
HERE = os.path.dirname(os.path.abspath(__file__))
env = dict(os.environ, **dict(kv.split('=', 1) for kv in os.environ.get('ENV', '').split(',') if kv))
for w in sizes:
    svg = f'{HERE}/rq-{w}.svg'
    open(svg, 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkstitch="http://inkstitch.org/namespace" width="20mm" height="20mm" '
                         f'viewBox="0 0 20 20"><path d="M 5 5 h {w} v {w} h -{w} z" fill="#000" {os.environ.get("ATTRS", "")}/></svg>')
    dump = f'{HERE}/rq-{w}.json'
    r = subprocess.run([B, 'plan', svg, '-o', f'{HERE}/rq-{w}.pes'], env=dict(env, SC_X_DUMP_PLAN=dump), capture_output=True, text=True)
    if r.returncode: print(w, 'failed'); continue
    d = json.load(open(dump))
    top = [s for s in d['sewn'] if s[2] == 'Top' and s[3] != 'Lock']
    # rows lie along x (angle 0), 0.25 mm apart: a stitch along a row covers its length along x at one y
    along = collections.defaultdict(float)
    for s in top:
        if abs(s[7] - s[5]) < 0.13:
            along[round((s[5] + s[7]) / 2 / 0.25)] += abs(s[6] - s[4])
    ys = sorted(along)
    lo, hi = round(-w / 2 / 0.25), round(w / 2 / 0.25)
    counts = collections.Counter()
    for y in range(lo, hi + 1):
        c = along.get(y, 0.0) / max(w * 0.7, 1e-9)
        counts['none' if c < 0.5 else 'once' if c < 1.6 else 'twice+'] += 1
    L = sum(math.hypot(s[6] - s[4], s[7] - s[5]) for s in top)
    print(f'square {w} mm: rows {dict(counts)}, thread over one layer {L / (w * w / 0.25):.2f}, thickest {d["engine"]["fills"]:.2f}, stitches {len(d["sewn"])}')
