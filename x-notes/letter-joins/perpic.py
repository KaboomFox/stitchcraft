"""Pictures that differ between two labels, per measure: python3 -I perpic.py A B [KIND ...]. Notes only."""
import json, os, sys
QL = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'quality-loop-work', 'sets')
a, b = sys.argv[1], sys.argv[2]; kinds = sys.argv[3:] or ['logos', 'text', 'patches']
M = ['stitches', 'moves', 'jumps_visible', 'thick', 'past', 'bare', 'small_bare', 'text_bare']
for k in kinds:
    for f in sorted(os.listdir(f'{QL}/{k}/design-{b}/rows')):
        try: ra, rb = json.load(open(f'{QL}/{k}/design-{a}/rows/{f}')), json.load(open(f'{QL}/{k}/design-{b}/rows/{f}'))
        except FileNotFoundError: continue
        x, y, c = ra['main'], rb['main'], rb['C']
        if all(x.get(m) == y.get(m) for m in M): continue
        print(k, f[:-5], ' | '.join(f"{m} {x.get(m) if not isinstance(x.get(m), float) else round(x[m], 2)}->{y.get(m) if not isinstance(y.get(m), float) else round(y[m], 2)} (C {c.get(m) if not isinstance(c.get(m), float) else round(c[m], 2)})" for m in M if x.get(m) != y.get(m)))
