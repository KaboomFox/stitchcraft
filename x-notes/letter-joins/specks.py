"""The specks of each design picture, as SC_X_SPECKS prints them: python3 -I specks.py BIN OUT.json SPECKS [KIND ...].
Sews each design picture (typed text by `stitch lettering`, images with the photo style) under rule A
(SC_X_ROWS=all, SC_X_ROWFIX=one,pieces,twice,ends) with SC_X_SPECKS=SPECKS and keeps every XSPECK line. Notes only."""
import json, os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
QL = os.path.join(HERE, '..', 'quality-loop-work', 'sets')
binp, out, specks = sys.argv[1], sys.argv[2], sys.argv[3]
kinds = sys.argv[4:] or ['logos', 'text', 'patches', 'images']
ENV = dict(os.environ, SC_X_ROWS='all', SC_X_ROWFIX='one,pieces,twice,ends', SC_X_SPECKS=specks)
rows = []
for kind in kinds:
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        pes = os.path.join(tempfile.gettempdir(), 'sp.pes')
        if m.get('typed'):
            L = m['letter']; cmd = [binp, 'lettering', L['words'], '--font', L['font'], '--height', str(L['height']), '-o', pes]
        else:
            cmd = [binp, 'plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto', *(['--style', 'photo'] if m.get('traced') else []), '-o', pes]
        r = subprocess.run(cmd, env=ENV, capture_output=True, text=True, timeout=900)
        found = [json.loads(l[len('XSPECK '):]) for l in r.stderr.splitlines() if l.startswith('XSPECK ')]
        for f in found: f.update(kind=kind, name=m['name'])
        rows.extend(found)
        said = r.stdout + r.stderr
        print(kind, m['name'], 'exit', r.returncode, 'specks', len(found), 'left out (SC-I0905)', len(re.findall(r'left out', said)), flush=True)
json.dump(rows, open(out, 'w'))
