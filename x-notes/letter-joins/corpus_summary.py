"""The font corpus, main (label m2, d016230c) beside a try: python3 -I corpus_summary.py LABEL [LABEL ...]. Notes only."""
import collections, json, os, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
SERIF = {'caladea', 'liberation-serif', 'merriweather', 'playfair-display', 'source-serif-4', 'abrilfatface', 'amiri', 'andadapro', 'domine',
         'gildadisplay', 'instrumentserif', 'marcellussc'}
SANS = {'carlito', 'ibmplexsansarabic', 'inter', 'lato', 'liberation-sans', 'montserrat', 'noto-sans-condensed', 'nunito-sans', 'open-sans', 'poppins',
        'roboto', 'source-sans-3'}
key = lambda r: (r['font'], r['h'], r['text'])
main = {key(r): r['branch'] for r in json.load(open(os.path.join(HERE, 'corpus-m2.json')))}
for label in sys.argv[1:]:
    rows = json.load(open(os.path.join(HERE, f'corpus-{label}.json')))
    print(f'\n## corpus, main d016230c beside {label}: {len(rows)} texts\n')
    print('| group | mm | texts | change | thickest lower/same/higher | median change of thickest | over 3.25 main → try | over 4 main → try | stitches, try over main (median) | jump threads fewer/same/more |')
    print('|---|---:|---:|---:|---|---:|---|---|---:|---|')
    fails, codes = [], collections.Counter()
    allch = []
    for kind in ('serif', 'sans', 'mono', 'display'):
        for h in (4, 5, 6, 7, 8):
            R = []
            for r in rows:
                fam = r['font'].split('/')[-2]
                k = 'serif' if fam in SERIF else 'sans' if fam in SANS else 'mono' if fam == 'liberation-mono' else 'display'
                if k != kind or r['h'] != h: continue
                m, b = main[key(r)], r['branch']
                if 'error' in b and 'error' not in m: fails.append((r['font'].split('/')[-1], h, r['text'], b['error'][:60]))
                if 'error' in m or 'error' in b: continue
                R.append((m, b))
            if not R: continue
            ch = [(m, b) for m, b in R if m['sha'] != b['sha']]
            allch += ch
            th = [(b['thick'] or 0) - (m['thick'] or 0) for m, b in ch]
            st = [(b['stitches'] or 1) / max(1, m['stitches'] or 1) for m, b in ch]
            cu = [(b['cut'] or 0) - (m['cut'] or 0) for m, b in ch]
            o = lambda lim, i: sum(((x[i]['thick'] or 0) > lim) for x in R)
            print(f"| {kind} | {h} | {len(R)} | {len(ch)} | {sum(t < -0.005 for t in th)}/{sum(abs(t) <= 0.005 for t in th)}/{sum(t > 0.005 for t in th)} | "
                  f"{np.median(th) if th else 0:+.2f} | {o(3.25, 0)} → {o(3.25, 1)} | {o(4.0, 0)} → {o(4.0, 1)} | {np.median(st) if st else 1:.2f} | "
                  f"{sum(c < 0 for c in cu)}/{sum(c == 0 for c in cu)}/{sum(c > 0 for c in cu)} |")
            for m, b in R:
                for c in set(b['codes']) - set(m['codes']): codes['+' + c] += 1
                for c in set(m['codes']) - set(b['codes']): codes['-' + c] += 1
    th = [(b['thick'] or 0) - (m['thick'] or 0) for m, b in allch]
    print(f'\nchanged texts {len(allch)}; thickest lower on {sum(t < -0.005 for t in th)}, higher on {sum(t > 0.005 for t in th)}; median change {np.median(th) if th else 0:+.2f}')
    print('failures that main sews:', fails)
    print('diagnostics gained (+) / lost (-), texts:', dict(sorted(codes.items())))
    up = sorted(((b['thick'] or 0) - (m['thick'] or 0), r['font'].split('/')[-1], r['h'], r['text'], m['thick'], b['thick'])
                for r in rows for m, b in [(main[key(r)], r['branch'])] if 'error' not in m and 'error' not in b)[-6:]
    print('most raised:', up)
