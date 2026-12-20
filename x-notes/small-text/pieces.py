"""Does a switch lose a piece, or leave a run untied? python3 -I pieces.py BIN LABEL [VAR=VALUE...] over the corpus.
From the plan dump: the elements that sew any stitch, and for every run (a stitch not starting where the one before
ended starts a new run) whether it starts and ends with a lock. Compared with bin/stitch-main's dump. Writes pieces-LABEL.json."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from concurrent.futures import ThreadPoolExecutor
CORPUS = '/root/.cache/stitchcraft/corpus'
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
binp, label = sys.argv[1], sys.argv[2]; env_extra = dict(kv.split('=', 1) for kv in sys.argv[3:])
od = f'{HERE}/out/pieces-{label}'; os.makedirs(od, exist_ok=True)


def read(b, i, env):
    m = rows[i]; dump = f'{od}/{i:04d}-{b}.json'
    subprocess.run([binp if b == 'x' else f'{HERE}/bin/stitch-main', 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', f'{od}/{i:04d}-{b}.dst'],
                   env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env), capture_output=True)
    d = json.load(open(dump)); os.remove(dump); os.remove(f'{od}/{i:04d}-{b}.dst')
    s = d['sewn']; runs = []; cur = []
    for k, q in enumerate(s):
        if k and (q[4], q[5]) != (s[k - 1][6], s[k - 1][7]):
            runs.append(cur); cur = []
        cur.append(q)
    if cur: runs.append(cur)
    untied = sum(1 for r in runs if r[0][2] != 'Lock' or r[-1][2] != 'Lock')
    count = {}
    for q in s:
        if q[2] not in ('Lock', 'Travel', 'Jump'): count[q[1]] = count.get(q[1], 0) + 1
    return dict(elements=sorted(count), runs=len(runs), untied=untied, roles=sorted({q[2] for q in s}))


def one(i):
    a, b = read('m', i, {}), read('x', i, env_extra)
    return dict(i=i, lost=[e for e in a['elements'] if e not in b['elements']], untied_main=a['untied'], untied=b['untied'], runs_main=a['runs'], runs=b['runs'], roles=b['roles'])


with ThreadPoolExecutor(2) as ex:
    res = list(ex.map(one, range(len(rows))))
json.dump(res, open(f'{HERE}/pieces-{label}.json', 'w'))
print(label, 'texts losing a piece:', [(r['i'], r['lost']) for r in res if r['lost']])
print(label, 'runs not tied at both ends: main', sum(r['untied_main'] for r in res), 'switch', sum(r['untied'] for r in res), 'texts', [r['i'] for r in res if r['untied'] > r['untied_main']][:20])
print(label, 'runs total main', sum(r['runs_main'] for r in res), 'switch', sum(r['runs'] for r in res), 'roles seen', sorted({x for r in res for x in r['roles']}))
