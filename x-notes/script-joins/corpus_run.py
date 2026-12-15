"""Sews the 1,455 corpus texts with one build and reads each file: `python3 -I corpus_run.py BIN LABEL`.
DST files in corpus/LABEL/NNNN.dst, rows (size, stitches, jumps, trims, thickest, file hash) in corpus/LABEL.json.
The same texts, fonts and heights as quality-loop-work/corpus_look.py (C's rows are in its c-rows.json)."""
import hashlib, json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
CORPUS = '/root/.cache/stitchcraft/corpus'
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
binp, label = sys.argv[1], sys.argv[2]
out = f'{HERE}/corpus/{label}'; os.makedirs(out, exist_ok=True)


def read(path):
    o = subprocess.run([binp, 'inspect', path], capture_output=True, text=True).stdout
    g = lambda pat: (re.search(pat, o) or [None, None])[1]
    return dict(w=float(g(r'size\s+([\d.]+) ×') or 0), h=float(g(r'size\s+[\d.]+ × ([\d.]+)') or 0), stitches=int(g(r'stitches\s+(\d+) stitches') or 0),
                jumps=int(g(r'(\d+) jumps') or 0), trims=int(g(r'(\d+) trims') or 0), thick=float(g(r'thickest ([\d.]+) fills') or 0))


def one(i):
    m = rows[i]; dst = f'{out}/{i:04d}.dst'
    if not os.path.exists(dst):
        subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', dst], capture_output=True)
    if not os.path.exists(dst):
        return dict(i=i, failed=True)
    r = read(dst); r['i'] = i; r['hash'] = hashlib.sha1(open(dst, 'rb').read()).hexdigest()[:16]
    return r


with ThreadPoolExecutor(2) as ex:
    res = list(ex.map(one, range(len(rows))))
json.dump(res, open(f'{HERE}/corpus/{label}.json', 'w'))
print(label, 'done', sum(1 for r in res if r.get('failed')), 'failed')
