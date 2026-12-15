"""Moves that SC_X_MOVES=c turns into jumps, sorted by what lies along them: python3 -I moves_dump.py BIN OUT.json KIND [ENV=V ...].
Sews each design picture of KIND once (images with the photo style, rule A's switches for the others) with
SC_X_MOVES=c and SC_X_MOVES_DUMP=1 and keeps each XMOVE line: length, fractions bare / on top of stitching sewn
before / under stitching sewn after, and its ends. Notes only."""
import json, os, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); QL = os.path.join(HERE, '..', 'quality-loop-work', 'sets')
binp, out, kind = sys.argv[1], sys.argv[2], sys.argv[3]
ENV = dict(os.environ, SC_X_MOVES='c', SC_X_MOVES_DUMP='1', **dict(kv.split('=', 1) for kv in sys.argv[4:]))
rows = []
for m in json.load(open(f'{QL}/{kind}/design/set.json')):
    pes = os.path.join(tempfile.gettempdir(), 'mv.pes')
    if m.get('typed'):
        L = m['letter']; cmd = [binp, 'lettering', L['words'], '--font', L['font'], '--height', str(L['height']), '-o', pes]
    else:
        cmd = [binp, 'plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto', *(['--style', 'photo'] if m.get('traced') else []), '-o', pes]
    r = subprocess.run(cmd, env=ENV, capture_output=True, text=True, timeout=1800)
    n = 0
    for l in r.stderr.splitlines():
        if l.startswith('XROUTED '):
            v = l.split()[1:]; rows.append(dict(name=m['name'], routed=True, length=float(v[0]), points=int(v[1]))); continue
        if l.startswith('XMOVE '):
            v = [float(x) for x in l.split()[1:]]
            rows.append(dict(name=m['name'], length=v[0], bare=v[1], on_top=v[2], under=v[3], at=v[4:8])); n += 1
    print(m['name'], r.returncode, n, flush=True)
json.dump(rows, open(out, 'w'))
