"""Sew every design picture (placement 0) with one build and one setting of SC_X_JUMPS, as the scorer sews
(score_lp.sew + run_ql's typed text and traced pictures), and convert each to DST with the reader.

  nice -n 19 python3 -I sew.py LABEL BIN [SC_X_JUMPS]     -> sewn/LABEL/NAME-main.{pes,dst,log}, sewn/LABEL/times.json
Design sets only: nothing under `unseen` is read."""
import csv, json, os, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
QL = '/home/claude/work/notes/quality-loop-work/sets'
G = '/home/claude/work/notes/gallery-work/gallery/index.csv'
READER = '/home/claude/work/targets/x-fixes-rel/release/stitch'


def metas():
    out = {}
    for kind in ('logos', 'patches', 'text', 'images'):
        src = f'{QL}/{kind}/design'; assert '/unseen' not in src
        for m in json.load(open(f'{src}/set.json')): out[m['name']] = (kind, m)
    return out


def args_for(binp, kind, m, pes):
    svg = f"{QL}/{kind}/design/svg/{m['name']}.svg"
    if m.get('typed'):
        L = m['letter']; return [binp, 'lettering', L['words'], '--font', L['font'], '--height', str(L['height']), '-o', pes]
    return [binp, 'plan', svg, '--auto', *(['--style', 'photo'] if m.get('traced') else []), '-o', pes]


def main():
    label, binp = sys.argv[1], sys.argv[2]; sw = sys.argv[3] if len(sys.argv) > 3 else ''
    env = dict(os.environ); env.pop('SC_X_JUMPS', None)
    if sw: env['SC_X_JUMPS'] = sw
    out = f'{HERE}/sewn/{label}'; os.makedirs(out, exist_ok=True)
    M = metas(); times = {}
    for r in csv.DictReader(open(G)):
        kind, m = M[r['set_name']]; pes = f"{out}/{m['name']}-main.pes"
        t = time.time(); p = subprocess.run(args_for(binp, kind, m, pes), capture_output=True, text=True, env=env, timeout=1800)
        times[m['name']] = round(time.time() - t, 2)
        open(pes[:-4] + '.log', 'w').write(p.stdout + p.stderr)
        if p.returncode == 0 and os.path.exists(pes):
            subprocess.run([READER, 'convert', '-o', pes[:-4] + '.dst', pes], capture_output=True)
        print(r['number'], m['name'], p.returncode, times[m['name']], flush=True)
    json.dump(dict(switch=sw, bin=binp, times=times), open(f'{out}/times.json', 'w'), indent=1)


if __name__ == '__main__':
    main()
