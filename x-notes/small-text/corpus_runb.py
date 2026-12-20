"""corpus_run.py with the time of each lettering run and, with --ways, the ways `best` kept:
python3 -I corpus_runb.py BIN LABEL [--ways]. DSTs in corpus/LABEL/, rows in corpus/LABEL.json as corpus_run.py, and each
row's `secs`, the wall time of `stitch lettering` alone (2 texts at a time, on a shared machine: compare runs made alike).
With --ways each text's SC_X_BEST_LOG goes to corpus/LABEL-ways/NNNN.log."""
import hashlib, json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
CORPUS = '/root/.cache/stitchcraft/corpus'
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
binp, label = sys.argv[1], sys.argv[2]; ways = '--ways' in sys.argv
out = f'{HERE}/corpus/{label}'; os.makedirs(out, exist_ok=True)
wd = f'{HERE}/corpus/{label}-ways'
if ways: os.makedirs(wd, exist_ok=True)


def read(path):
    o = subprocess.run([binp, 'inspect', path], capture_output=True, text=True).stdout
    g = lambda pat: (re.search(pat, o) or [None, None])[1]
    return dict(w=float(g(r'size\s+([\d.]+) ×') or 0), h=float(g(r'size\s+[\d.]+ × ([\d.]+)') or 0), stitches=int(g(r'stitches\s+(\d+) stitches') or 0),
                jumps=int(g(r'(\d+) jumps') or 0), trims=int(g(r'(\d+) trims') or 0), thick=float(g(r'thickest ([\d.]+) fills') or 0))


def one(i):
    m = rows[i]; dst = f'{out}/{i:04d}.dst'
    env = dict(os.environ)
    if ways:
        env['SC_X_BEST_LOG'] = f'{wd}/{i:04d}.log'
        if os.path.exists(env['SC_X_BEST_LOG']): os.remove(env['SC_X_BEST_LOG'])
    t = time.monotonic()
    subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', dst], capture_output=True, env=env)
    secs = time.monotonic() - t
    if not os.path.exists(dst):
        return dict(i=i, failed=True, secs=secs)
    r = read(dst); r['i'] = i; r['secs'] = secs; r['hash'] = hashlib.sha1(open(dst, 'rb').read()).hexdigest()[:16]
    return r


t0 = time.monotonic()
with ThreadPoolExecutor(2) as ex:
    res = list(ex.map(one, range(len(rows))))
json.dump(res, open(f'{HERE}/corpus/{label}.json', 'w'))
print(label, 'done', sum(1 for r in res if r.get('failed')), 'failed; lettering secs summed', round(sum(r['secs'] for r in res), 1), 'wall', round(time.monotonic() - t0, 1))
