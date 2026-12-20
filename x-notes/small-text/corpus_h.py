"""main | switch | C on the corpus by height: python3 -I corpus_h.py SWITCH_LABEL [BASE=main]. Same-face texts (C's
picture reads as ours, as corpus_cmp.py). Thickest, stitches, jumps, runs and lock-like end stitches (roles.py's DST
reading, the same for all three) as medians; texts that change, rise, fall (by more than 0.05 fills: thickness
readings are noisy), go over 3.25. Writes corpus-h-SWITCH.md."""
import json, os, sys, statistics as st
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import roles as R
QL = '/home/claude/work/notes/quality-loop-work'
B = sys.argv[1]; A = sys.argv[2] if len(sys.argv) > 2 else 'main'
a = json.load(open(f'{HERE}/corpus/{A}.json')); b = json.load(open(f'{HERE}/corpus/{B}.json'))
crow = json.load(open(f'{QL}/corpus-look/c-rows.json')); same = json.load(open(f'{QL}/corpus-look/c-same.json'))
dst = {}
def split(label, i):
    k = (label, i)
    if k not in dst:
        dst[k] = R.dst_split(f'{QL}/corpus-look/c/{i:04d}.dst' if label == 'C' else f'{HERE}/corpus/{label}/{i:04d}.dst')
    return dst[k]
out = []; p = lambda *x: out.append(' '.join(str(v) for v in x))
changed = {i for i in range(len(a)) if a[i].get('hash') != b[i].get('hash')}
p(f'# {A} | {B} | C on the corpus\n\ntexts whose file changes: {len(changed)} of {len(a)}; failed {sum(1 for r in b if r.get("failed"))}\n')
p(f'| height | changed / texts | rise / fall (>0.05) | median change of changed | over 3.25 {A} / {B} |')
p('|---|---:|---:|---:|---:|')
for h in (4, 5, 6, 7, 8, None):
    ids = [i for i in range(len(a)) if h is None or crow[i]['h'] == h]; ch = [i for i in ids if i in changed]
    d = [b[i]['thick'] - a[i]['thick'] for i in ch]
    p(f'| {h or "all"} | {len(ch)} / {len(ids)} | {sum(1 for x in d if x > 0.05)} / {sum(1 for x in d if x < -0.05)} | {st.median(d) if d else 0:+.2f} | '
      f'{sum(1 for i in ids if a[i]["thick"] > 3.25)} / {sum(1 for i in ids if b[i]["thick"] > 3.25)} |')
p(f'\nSame-face texts (C reads as ours, same >= 0.6), medians {A} / {B} / C:\n')
p('| height | n | thickest | stitches | jumps | runs | lock-like end stitches | over 3.25 |')
p('|---|---:|---|---|---|---|---|---|')
for h in (4, 5, 6, 7, 8, None):
    ids = [i for i in range(len(a)) if (h is None or crow[i]['h'] == h) and crow[i]['c'] and same[str(i)] >= 0.6]
    th = lambda s, i: crow[i]['c']['thick'] if s == 'C' else (a if s == A else b)[i]['thick']
    f = lambda s, k: st.median((crow[i]['c'][k] if s == 'C' else (a if s == A else b)[i][k]) for i in ids)
    g = lambda s, k: st.median(split(s, i)[k] for i in ids)
    p(f'| {h or "all"} | {len(ids)} | ' + ' / '.join(f'{st.median(th(s, i) for i in ids):.2f}' for s in (A, B, 'C')) + ' | '
      + ' | '.join(' / '.join(f'{f(s, k):.0f}' for s in (A, B, 'C')) for k in ('stitches', 'jumps')) + ' | '
      + ' | '.join(' / '.join(f'{g(s, k):.0f}' for s in (A, B, 'C')) for k in ('runs', 'end_stitches')) + ' | '
      + ' / '.join(str(sum(1 for i in ids if th(s, i) > 3.25)) for s in (A, B, 'C')) + ' |')
up = sorted(changed, key=lambda i: b[i]['thick'] - a[i]['thick'], reverse=True)[:8]
p('\nmost raised:', [(i, crow[i]['fam'], crow[i]['h'], crow[i]['text'], a[i]['thick'], b[i]['thick']) for i in up])
p('newly over 3.25:', [(i, crow[i]['fam'], crow[i]['h'], crow[i]['text'], a[i]['thick'], b[i]['thick']) for i in sorted(changed) if b[i]['thick'] > 3.25 >= a[i]['thick']])
p('size change > 0.2 mm:', [(i, crow[i]['fam'], a[i]['w'], b[i]['w'], a[i]['h'], b[i]['h']) for i in sorted(changed) if abs(a[i]['w'] - b[i]['w']) > 0.2 or abs(a[i]['h'] - b[i]['h']) > 0.2])
open(f'{HERE}/corpus-h-{B}.md', 'w').write('\n'.join(out) + '\n'); print('\n'.join(out))
