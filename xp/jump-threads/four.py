"""Thickest at the scorer's 4 placements, for pictures and switch settings: python3 -I four.py BIN SWITCH NAME...
(SWITCH '-' = off). Placed drawings are written by score_lp.placed under our own sets/ folder."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import board
S, R = board.S, board.R
binp, sw, names = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3:]
env = dict(os.environ); env.pop('SC_X_JUMPS', None)
if sw != '-': env['SC_X_JUMPS'] = sw
M = {}
for kind in ('logos', 'patches', 'text', 'images'):
    for m in json.load(open(f'{board.QL}/{kind}/design/set.json')): M[m['name']] = (kind, m)
out = f'{HERE}/four/{sw.replace(",", "+")}'; os.makedirs(out, exist_ok=True)
for name in names:
    kind, m = M[name]; D, _ = board.use(kind); th = []
    for k, (dx, dy) in enumerate(S.OFFSETS):
        svg = S.placed(f'{D}/svg/{name}.svg', name, k, dx, dy); pes = f'{out}/{name}-{k}.pes'
        args = [binp, 'plan', svg, '--auto', *(['--style', 'photo'] if m.get('traced') else []), '-o', pes]
        subprocess.run(args, capture_output=True, env=env)
        th.append(S.inspect(pes)['thick'])
    print(name, sw, th, sorted(th)[1:3], flush=True)
