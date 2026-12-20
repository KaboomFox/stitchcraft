"""Round 5: the ways log (SC_X_BEST_LOG) of every design logo and patch at placement 0 (never unseen).
python3 -I ways5run.py BIN OUTDIR  -> OUTDIR/NAME.log, OUTDIR/NAME.pes"""
import json, os, subprocess, sys
QL = '/home/claude/work/notes/quality-loop-work/sets'
BIN, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
for kind in ('logos', 'patches'):
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        log = f"{OUT}/{m['name']}.log"
        if os.path.exists(log): os.remove(log)
        env = dict(os.environ, SC_X_BEST_LOG=log)
        r = subprocess.run([BIN, 'plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto', '-o', f"{OUT}/{m['name']}.pes"], env=env, capture_output=True)
        print(m['name'], r.returncode, flush=True)
