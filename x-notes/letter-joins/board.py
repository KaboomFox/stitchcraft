"""Main | tries | C on the design sets, medians from the scored rows: python3 -I board.py LABEL [LABEL ...] (the first is main)."""
import glob, json, os, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
QL = os.path.join(HERE, '..', 'quality-loop-work', 'sets')
MEASURES = [('thick', 'thickest, fills (median of 4)'), ('stitches', 'stitches'), ('moves', 'threads to cut'), ('holes', 'needle holes in 1 mm²'),
            ('past', 'past the drawn edge, mm'), ('bare', 'bare %'), ('text_bare', 'all text bare %'), ('small_bare', 'small text bare %'),
            ('jumps_visible', 'jumps left visible'), ('longest', 'longest stitch, mm')]
labels = sys.argv[1:]
for kind in os.environ.get('KINDS', 'logos text patches').split():
    rows = {l: {os.path.basename(f)[:-5]: json.load(open(f)) for f in glob.glob(f'{QL}/{kind}/design-{l}/rows/*.json')} for l in labels}
    names = sorted(set.intersection(*[set(r) for r in rows.values()]))
    print(f'\n### {kind}: {len(names)} design pictures\n')
    print('| measure | ' + ' | '.join(labels) + ' | C |')
    print('|---|' + '---:|' * (len(labels) + 1))
    for key, title in MEASURES:
        cells = []
        for l in labels:
            v = [rows[l][n]['main'].get(key) for n in names if 'error' not in rows[l][n]['main']]
            v = [x for x in v if x is not None]
            cells.append(f'{np.median(v):.2f}' if v else '')
        c = [rows[labels[0]][n]['C'].get(key) for n in names]
        c = [x for x in c if x is not None]
        print(f'| {title} | ' + ' | '.join(cells) + f" | {np.median(c):.2f} |" if c else ' |')
    fails = {l: [n for n in names if 'error' in rows[l][n]['main']] for l in labels}
    print('\nfailed to sew:', fails)
    for l in labels[1:]:
        t = [(n, rows[labels[0]][n]['main'].get('thick'), rows[l][n]['main'].get('thick'), rows[l][n]['C'].get('thick')) for n in names]
        up = [(n, a, b) for n, a, b, c in t if a is not None and b is not None and b > a + 0.3]
        over = [(n, b) for n, a, b, c in t if b is not None and b > 3.25 and (a or 0) <= 3.25]
        within = sum(1 for n, a, b, c in t if b is not None and c is not None and b <= c + 0.3)
        st = [(rows[l][n]['main'].get('stitches'), rows[l][n]['C'].get('stitches')) for n in names]
        st5 = sum(1 for b, c in st if b and c and abs(b - c) <= 0.05 * c)
        both = sum(1 for n, a, b, c in t if b is not None and c is not None and b <= c + 0.3
                   and abs(rows[l][n]['main']['stitches'] - rows[l][n]['C']['stitches']) <= 0.05 * rows[l][n]['C']['stitches'])
        print(f'{l}: thicker than main by more than 0.3: {up}; newly over 3.25: {over}; within 0.3 of C: {within} of {len(t)}; '
              f'stitches within 5 % of C: {st5}; both (parity): {both}')
