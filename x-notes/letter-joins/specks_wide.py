"""Left-out specks of drawn pictures beyond the design sets: python3 -I specks_wide.py BIN OUT.json. Each folder's SVGs
are sewn under rule A with SC_X_SPECKS=dump (the traced folders with the photo style). Notes only; no unseen folder."""
import glob, json, os, subprocess, sys, tempfile
N = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); W = os.environ.get('LJ_TREE', '.')
FOLDERS = [(f'{N}/thin-parts-proof-work/design/placed', False), (f'{N}/x-point-work/svg', False), (f'{N}/x-corners-work/svg', False),
           (f'{N}/x-rings-work/svg', False), (f'{N}/x-narrow-work/svg', False), (f'{W}/docs/fixtures', False),
           (f'{W}/conformance/fixtures/svg', False), (f'{N}/x-photos-work/vt', True), (f'{N}/style-set-work/vt', True)]
binp, out = sys.argv[1], sys.argv[2]
ENV = dict(os.environ, SC_X_ROWS='all', SC_X_ROWFIX='one,pieces,twice,ends', SC_X_SPECKS='dump')
rows, n = [], 0
for folder, photo in FOLDERS:
    for svg in sorted(glob.glob(f'{folder}/*.svg')):
        if 'unseen' in svg or 'heldout' in svg: continue
        pes = os.path.join(tempfile.gettempdir(), 'w.pes')
        try:
            r = subprocess.run([binp, 'plan', svg, '--auto', *(['--style', 'photo'] if photo else []), '-o', pes], env=ENV, capture_output=True, text=True, timeout=600)
        except subprocess.TimeoutExpired:
            print('timeout', svg, flush=True); continue
        n += 1
        for l in r.stderr.splitlines():
            if l.startswith('XSPECK '):
                f = json.loads(l[7:]); f.update(svg=os.path.relpath(svg, os.path.join(N, '..'))); rows.append(f)
                print(f['svg'], f['id'], f['at'], f['area'], f['length'], f['near'], flush=True)
json.dump(rows, open(out, 'w'))
print('pictures', n, 'left-out specks', len(rows))
