"""x/letter-joins: the font corpus, main beside a switch: LJ_BIN=BIN python3 -I lj_corpus.py LABEL [ENV=VALUE ...]

The 1,455 texts of margins-serif-work's s5 corpus (97 font files, capitals 4 to 8 mm, 3 texts). The texts come from
s5-corpus.json (its rows of main 65837cf2 are kept as `main` but not compared: main moved to d016230c, so main is
sewn again as a label of its own, with no switch). The binary sews each text with the switches, under the same file name, so that equal files mean equal stitching. Rows go to
corpus-LABEL.json, resumable. Notes only.
"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
MS = os.path.join(HERE, '..', 'margins-serif-work')
sys.path.insert(0, MS)
import s5_corpus as S                                     # its one() sews a text and reads it back

S.WHO['x'] = os.environ.get('LJ_BIN') or os.path.join(HERE, 'bin', 'stitch-x3')
label, envs = sys.argv[1], dict(kv.split('=', 1) for kv in sys.argv[2:])
S.ENV['x'] = dict(os.environ, **envs)
S.OUT = os.path.join(HERE, 'corpus-pes'); os.makedirs(S.OUT, exist_ok=True)
main = json.load(open(os.path.join(MS, 's5-corpus.json')))
path = os.path.join(HERE, f'corpus-{label}.json')
rows = json.load(open(path)) if os.path.exists(path) else []
done = {(r['font'], r['h'], r['text']) for r in rows}
for m in main:
    key = (m['font'], m['h'], m['text'])
    if key in done: continue
    font = os.path.join(S.CORPUS, m['font'])
    rows.append(dict(font=m['font'], h=m['h'], text=m['text'], kind=m['kind'], main=m['main'], branch=S.one('x', font, m['h'], m['text'])))
    if len(rows) % 25 == 0: json.dump(rows, open(path, 'w'))
json.dump(rows, open(path, 'w'))
print('done', len(rows))
