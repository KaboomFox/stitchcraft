"""Small square fills planned as drawn: python3 -I retrace.py BIN [SIZES]. Prints, for each, the fill's stitches,
how many come straight back along the stitch before (a retrace), and the thickest spot."""
import json, os, subprocess, sys
B = sys.argv[1]
sizes = [float(x) for x in sys.argv[2:]] or [1.0, 1.3, 1.6, 2.0, 3.0]
HERE = os.path.dirname(os.path.abspath(__file__))
for w in sizes:
    svg = f'{HERE}/sq-{w}.svg'
    open(svg, 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkstitch="http://inkstitch.org/namespace" width="20mm" height="20mm" viewBox="0 0 20 20">'
                         f'<path d="M 5 5 h {w} v {w} h -{w} z" fill="#000" {os.environ.get("ATTRS", "")}/></svg>')
    dump = f'{HERE}/sq-{w}.json'
    r = subprocess.run([B, 'plan', svg, '-o', f'{HERE}/sq-{w}.pes'], env=dict(os.environ, SC_X_DUMP_PLAN=dump), capture_output=True, text=True)
    if r.returncode: print(w, 'failed', r.stdout[-300:], r.stderr[-300:]); continue
    d = json.load(open(dump))
    top = [s for s in d['sewn'] if s[2] == 'Top']
    back = sum(1 for a, b in zip(top, top[1:]) if abs(a[4] - b[6]) < 1e-6 and abs(a[5] - b[7]) < 1e-6 and abs(a[6] - b[4]) < 1e-6 and abs(a[7] - b[5]) < 1e-6)
    print(f'square {w} mm: {len(d["sewn"])} stitches, {len(top)} top, retraced {back}, thickest {d["engine"]["fills"]:.2f}')
    if '-v' in os.environ.get('V', ''):
        for s in d['sewn']: print('  ', s[2], f'({s[4]:.2f},{s[5]:.2f}) -> ({s[6]:.2f},{s[7]:.2f})')
