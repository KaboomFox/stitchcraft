"""Ways kept by ends,best,all on the design logos and patches (placement 0): python3 -I ways4.py
Reads out/r4ways/NAME.log (SC_X_BEST_LOG), the last line of each element; counts what was kept and why main was."""
import glob, os, re, collections
tot = collections.Counter(); why = collections.Counter(); drops = []
for f in sorted(glob.glob('out/r4ways/*.log')):
    n = os.path.basename(f)[:-4]; kind = 'patches' if n[:2] in ('dp', 'qp') else 'logos'
    last = {}
    for line in open(f):
        el, kept, ways = line.rstrip('\n').split('\t'); last[el] = (kept, ways)
    for el, (kept, ways) in last.items():
        w = {k: tuple(float(x) for x in v.split('/')) for k, v in (p.split('=') for p in ways.split())}
        tot[(kind, kept)] += 1
        if 'sections' in w and 'main' in w:
            m, s = w['main'], w['sections']
            if kept == 'main':
                if s[1] > m[1] and s[0] < m[0] - 0.05: why[(kind, 'sections lower by > 0.05 but needs a cut more')] += 1
                elif s[0] > m[0] + 0.05: why[(kind, 'sections thicker by > 0.05')] += 1
                else: why[(kind, 'within 0.05: tie-break (cuts, end, stitches)')] += 1
            else:
                drops.append((m[0] - s[0], n, el))
for k, v in sorted(tot.items()): print(k, v)
for k, v in sorted(why.items()): print('main kept:', k, v)
drops.sort(reverse=True); print('largest drops kept (main - sections read alone):', [(round(d, 2), n, e) for d, n, e in drops[:12]])
