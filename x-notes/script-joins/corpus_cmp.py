"""main | join | C on the corpus: python3 -I corpus_cmp.py A B (labels of corpus_run.py). Writes corpus-cmp.md."""
import json, sys, collections, statistics as st
QL = '/home/claude/work/notes/quality-loop-work'
A, B = sys.argv[1], sys.argv[2]
a = json.load(open(f'corpus/{A}.json')); b = json.load(open(f'corpus/{B}.json'))
crow = json.load(open(f'{QL}/corpus-look/c-rows.json')); same = json.load(open(f'{QL}/corpus-look/c-same.json'))
out = []
p = lambda *x: out.append(' '.join(str(v) for v in x))
fail = [(r['i']) for r in b if r.get('failed')]; failA = [r['i'] for r in a if r.get('failed')]
p(f'failed: {A} {len(failA)}, {B} {len(fail)}')
changed = [i for i in range(len(a)) if a[i].get('hash') != b[i].get('hash')]
p(f'texts whose file changes: {len(changed)} of {len(a)}')
fam_all = collections.Counter(c['fam'] for c in crow); fam_ch = collections.Counter(crow[i]['fam'] for i in changed)
p('faces with a change (changed / texts):', ', '.join(f'{f} {fam_ch[f]}/{fam_all[f]}' for f in sorted(fam_ch, key=lambda f: -fam_ch[f])))
p('faces with no change:', len([f for f in fam_all if not fam_ch[f]]), 'of', len(fam_all))
ok = [i for i in range(len(a)) if crow[i]['c'] and same[str(i)] >= 0.6 and not a[i].get('failed') and not b[i].get('failed')]
def row(name, ids):
    if not ids: return
    m = lambda src, k: st.median(src[i][k] for i in ids) if src is not crow else st.median(crow[i]['c'][k] for i in ids)
    over = lambda src: sum(1 for i in ids if (src[i]['thick'] if src is not crow else crow[i]['c']['thick']) > 3.25)
    p(f'| {name} | {len(ids)} | ' + ' | '.join(f'{m(a,k):.2f} / {m(b,k):.2f} / {m(crow,k):.2f}' if k == 'thick' else f'{m(a,k):.0f} / {m(b,k):.0f} / {m(crow,k):.0f}' for k in ('thick', 'stitches', 'jumps', 'trims')) + f' | {over(a)} / {over(b)} / {over(crow)} |')
p(f'\n| same-face texts | n | thickest {A} / {B} / C | stitches | jumps | trims | over 3.25 |')
p('|---|---:|---|---|---|---|---|')
row('all', ok)
row('changed', [i for i in ok if i in set(changed)])
for f in sorted({crow[i]['fam'] for i in changed}):
    row(f, [i for i in ok if crow[i]['fam'] == f])
p('\nchanged texts, thickest change (B - A): lower', sum(1 for i in changed if b[i]['thick'] < a[i]['thick'] - 0.005), 'higher', sum(1 for i in changed if b[i]['thick'] > a[i]['thick'] + 0.005),
  'median', round(st.median(b[i]['thick'] - a[i]['thick'] for i in changed), 3) if changed else 0)
up = sorted(changed, key=lambda i: b[i]['thick'] - a[i]['thick'], reverse=True)[:8]
p('most raised:', [(i, crow[i]['fam'], crow[i]['h'], crow[i]['text'], a[i]['thick'], b[i]['thick'], crow[i]['c']['thick'] if crow[i]['c'] else None) for i in up])
dn = sorted(changed, key=lambda i: b[i]['thick'] - a[i]['thick'])[:8]
p('most lowered:', [(i, crow[i]['fam'], crow[i]['h'], crow[i]['text'], a[i]['thick'], b[i]['thick'], crow[i]['c']['thick'] if crow[i]['c'] else None) for i in dn])
p('newly over 3.25:', [(i, crow[i]['fam'], crow[i]['h'], a[i]['thick'], b[i]['thick']) for i in changed if b[i]['thick'] > 3.25 >= a[i]['thick']])
p('size change > 0.2 mm on changed:', [(i, crow[i]['fam'], a[i]['w'], b[i]['w'], a[i]['h'], b[i]['h']) for i in changed if abs(a[i]['w'] - b[i]['w']) > 0.2 or abs(a[i]['h'] - b[i]['h']) > 0.2])
open(f'corpus-cmp-{A}-{B}.md', 'w').write('\n'.join(out) + '\n'); print('\n'.join(out))
