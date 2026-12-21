"""Item 4: 200 corpus texts (random.Random(20261221).sample of the 1,455), lettered by one build with and without
`order,hide`, against C's files of the same texts. python3 -I corpus200.py BIN
Writes corpus200/{off,oh}/NNNN.dst and corpus200.json (jumps measure and thickest per text)."""
import json, os, random, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import jumps
CORPUS = '/root/.cache/stitchcraft/corpus'
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
C = '/home/claude/work/notes/quality-loop-work/corpus-look/c'
R = '/home/claude/work/targets/x-fixes-rel/release/stitch'
binp = os.path.abspath(sys.argv[1]); pick = sorted(random.Random(20261221).sample(range(len(rows)), 200))


def thick(f):
    o = subprocess.run([R, 'inspect', f], capture_output=True, text=True).stdout
    m = re.search(r'thickest ([\d.]+) fills', o); return float(m.group(1)) if m else None


def one(i):
    m = rows[i]; out = {'i': i}
    for lab, sw in (('off', None), ('oh', 'order,hide')):
        os.makedirs(f'{HERE}/corpus200/{lab}', exist_ok=True); dst = f'{HERE}/corpus200/{lab}/{i:04d}.dst'
        env = dict(os.environ); env.pop('SC_X_JUMPS', None)
        if sw: env['SC_X_JUMPS'] = sw
        if not os.path.exists(dst):
            subprocess.run(['nice', '-n', '19', binp, 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', dst], capture_output=True, env=env)
        if os.path.exists(dst):
            j = jumps.measure(jumps.decode(dst)); out[lab] = dict(n=j['n'], longest=j['longest'], sum=j['sum'], thick=thick(dst))
    c = f'{C}/{i:04d}.dst'
    if os.path.exists(c):
        j = jumps.measure(jumps.decode(c)); out['C'] = dict(n=j['n'], longest=j['longest'], sum=j['sum'], thick=thick(c))
    return out


with ThreadPoolExecutor(2) as ex:
    res = list(ex.map(one, pick))
json.dump(res, open(f'{HERE}/corpus200.json', 'w'))
ok = [r for r in res if 'off' in r and 'oh' in r]
worse = [r['i'] for r in ok if r['oh']['sum'] > r['off']['sum'] + 0.05 or r['oh']['longest'] > r['off']['longest'] + 0.05]
bar = lambda l: sum(1 for r in ok if 'C' in r and r[l]['sum'] <= r['C']['sum'] and r[l]['longest'] <= r['C']['longest'] + 2)
tw = [r['i'] for r in ok if r['oh']['thick'] and r['off']['thick'] and r['oh']['thick'] > r['off']['thick'] + 0.1]
withc = sum(1 for r in ok if 'C' in r)
print(f"texts {len(ok)} (with C {withc}); sum main {sum(r['off']['sum'] for r in ok):.0f} oh {sum(r['oh']['sum'] for r in ok):.0f}; "
      f"longest median main {sorted(r['off']['longest'] for r in ok)[len(ok)//2]:.1f} oh {sorted(r['oh']['longest'] for r in ok)[len(ok)//2]:.1f}; "
      f"bar vs C main {bar('off')} oh {bar('oh')} of {withc}; worse than main {len(worse)} {worse[:20]}; thicker by >0.1: {len(tw)} {tw[:20]}")
