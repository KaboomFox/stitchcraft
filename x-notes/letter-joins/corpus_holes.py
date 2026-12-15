"""Needle holes in 1 mm² on the font corpus (the scorer's measure, compare.numbers): python3 -I corpus_holes.py LABEL BIN [ENV=V ...].
Sews each text of margins-serif-work's s5 corpus with BIN and the switches, decodes it and keeps the most needle
points in one 1 mm square, with stitches and thickest from inspect. Rows: corpus-holes-LABEL.json. Notes only."""
import json, os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); N = os.path.join(HERE, '..')
sys.path.insert(0, os.path.join(N, 'margins-serif-work')); sys.path.insert(0, os.path.join(N, 'x-zigzag-work'))
import s5_corpus as S, compare
label, binp = sys.argv[1], sys.argv[2]
env = dict(os.environ, **dict(kv.split('=', 1) for kv in sys.argv[3:]))
rows = []
pes = os.path.join(tempfile.gettempdir(), 'ch.pes')
for m in json.load(open(os.path.join(N, 'margins-serif-work', 's5-corpus.json'))):
    font = os.path.join(S.CORPUS, m['font'])
    r = subprocess.run([binp, 'lettering', '--font', font, '--height', str(m['h']), '-o', pes, S.TEXTS[m['text']]], capture_output=True, text=True, timeout=900, env=env)
    if r.returncode != 0: rows.append(dict(font=m['font'], h=m['h'], text=m['text'], error=True)); continue
    num = compare.numbers(compare.decode(pes))
    info = subprocess.run([binp, 'inspect', pes], capture_output=True, text=True).stdout
    g = re.search(r'thickest ([\d.]+) fills', info)
    rows.append(dict(font=m['font'], h=m['h'], text=m['text'], holes=num['holes'], stitches=num['stitches'], thick=float(g.group(1)) if g else None))
json.dump(rows, open(os.path.join(HERE, f'corpus-holes-{label}.json'), 'w'))
print('done', len(rows))
