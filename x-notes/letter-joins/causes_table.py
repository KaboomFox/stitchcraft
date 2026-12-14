"""Tables of the cause split: python3 -I causes_table.py LABEL [LABEL2]. Reads out/LABEL/*.json from causes.py."""
import glob, json, os, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
ORDER = ['one layer', 'other satin elements on it', 'satin doubled in itself', 'other fill elements on it', 'fill doubled in itself',
         'run top', 'underlay of satin', 'underlay of fill', 'underlay of run', 'base layer', 'travel', 'lock']


def rows(label):
    return [json.load(open(f)) for f in sorted(glob.glob(f'{HERE}/out/{label}/*.json'))]


def table(label):
    R = [r for r in rows(label) if r.get('grids')]
    print(f'\n## {label}: {len(R)} pictures\n')
    for group, sel in (('all', R), ('logos', [r for r in R if r['kind'] == 'logos']), ('text, picture', [r for r in R if r['kind'] == 'text' and not r['typed']]),
                       ('text, typed', [r for r in R if r['typed']])):
        if not sel: continue
        print(f"{group}: {len(sel)} pictures; thickest, engine median {np.median([r['max'] for r in sel]):.2f}, 4-grid median of medians "
              f"{np.median([r['median4'] for r in sel]):.2f}, file (inspect) median {np.median([r['inspect'] for r in sel if r.get('inspect')]):.2f}")
    # the thickest spot of each grid, averaged over the 4 grids, then over pictures
    print('\n| cause | at the thickest spot, mean fills | share of the thread above one layer | at every spot of 3 fills or more, share above one layer |')
    print('|---|---:|---:|---:|')
    tot, tot3 = {}, {}
    for r in R:
        for g in r['grids']:
            for c, v in g['thickest'].items():
                if c != 'satin columns here': tot[c] = tot.get(c, 0) + v / len(r['grids']) / len(R)
            for c, v in g['thick_sum'].items():
                if c != 'satin columns here': tot3[c] = tot3.get(c, 0) + v
    above = sum(v for c, v in tot.items() if c != 'one layer')
    above3 = sum(v for c, v in tot3.items() if c != 'one layer')
    for c in ORDER + sorted(set(tot) - set(ORDER)):
        if c in tot or c in tot3:
            sh = '' if c == 'one layer' else f"{100 * tot.get(c, 0) / above:.0f} %"
            sh3 = '' if c == 'one layer' else f"{100 * tot3.get(c, 0) / above3:.0f} %" if above3 else ''
            print(f"| {c} | {tot.get(c, 0):.2f} | {sh} | {sh3} |")
    print(f"| total | {sum(tot.values()):.2f} | | spots {sum(g['thick_spots'] for r in R for g in r['grids'])} over 4 grids |")
    # which kind of pile makes the thickest spot
    kinds = {}
    for r in R:
        for g in r['grids']:
            t = g['thickest']
            parts = {c: v for c, v in t.items() if c not in ('one layer', 'satin columns here')}
            big = max(parts, key=parts.get) if parts else 'one layer'
            kinds[big] = kinds.get(big, 0) + 1
    print('\nThe largest cause above one layer at the thickest spot (pictures x 4 grids):', dict(sorted(kinds.items(), key=lambda x: -x[1])))


for label in sys.argv[1:]:
    table(label)
