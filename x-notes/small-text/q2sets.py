"""Round 4, question 2: which moves become cuts with `sections` on the design logos (never `unseen`).
python3 -I q2sets.py BIN LABEL [--env K=V] [names...]: dumps to out/q2s-LABEL/ (placement 0), compared with out/q1s-main.
A cut is a gap between 2 sewn stitches over 0.05 mm that a lock ends and a lock starts (the dump's roles); a sewn move
is a gap with no lock round it. Each cut of the variant is classed against main's pairs of elements."""
import json, math, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); QL = '/home/claude/work/notes/quality-loop-work/sets'

def moves(d):
    s = d['sewn']; out = []
    for a, b in zip(s, s[1:]):
        g = math.hypot(b[4] - a[6], b[5] - a[7])
        ea = d['elements'][a[1]] if a[1] is not None else None; eb = d['elements'][b[1]] if b[1] is not None else None
        if g > 0.05:
            out.append((ea, eb, round(g, 2), a[2] == 'Lock' and b[2] == 'Lock', a[0] != b[0]))
        elif ea != eb:                                   # a sewn move: the next element's first stitch from here
            out.append((ea, eb, round(math.hypot(b[6] - b[4], b[7] - b[5]), 2), False, a[0] != b[0]))
    return out

def main():
    a = sys.argv[1:]; binp, label = a[0], a[1]; a = a[2:]; env, want = {}, []
    while a:
        x = a.pop(0)
        if x == '--env': k, v = a.pop(0).split('=', 1); env[k] = v
        else: want.append(x)
    od = f'{HERE}/out/q2s-{label}'; os.makedirs(od, exist_ok=True); tot = {}
    for m in json.load(open(f'{QL}/logos/design/set.json')):
        n = m['name']
        if want and n not in want: continue
        dump = f'{od}/{n}.dump.json'
        subprocess.run([binp, 'plan', f'{QL}/logos/design/svg/{n}.svg', '--auto', '-o', f'{od}/{n}.pes'], env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env), capture_output=True)
        dm = json.load(open(f'{HERE}/out/q1s-main/{n}.dump.json')); dv = json.load(open(dump))
        mm, mv = moves(dm), moves(dv)
        main_cut = {(x[0], x[1]) for x in mm if x[3]}; main_sewn = {(x[0], x[1]): x[2] for x in mm if not x[3]}
        main_pairs = set(main_cut) | set(main_sewn)
        k = {}
        for ea, eb, g, cut, colour in mv:
            if not cut: continue
            if colour: c = 'thread change'
            elif ea == eb: c = 'inside one element (between its sections)'
            elif (ea, eb) in main_cut: c = 'cut on main too'
            elif (ea, eb) in main_sewn: c = f'sewn on main'
            else: c = 'a pair main does not sew one after the other'
            k.setdefault(c, []).append((ea, eb, g))
        nm, nv = sum(x[3] for x in mm), sum(x[3] for x in mv)
        print(f"{n}: cuts main {nm} -> {label} {nv}; " + '; '.join(f"{c}: {len(v)}" for c, v in k.items()), flush=True)
        for c, v in k.items():
            if c not in ('cut on main too', 'thread change'):
                for ea, eb, g in v:
                    gm = main_sewn.get((ea, eb))
                    print(f"     {c}: {ea} -> {eb} gap {g} mm" + (f' (main sewed it, gap {gm})' if gm is not None else ''))
            tot[c] = tot.get(c, 0) + len(v)
        # main's cuts that the variant no longer has
        vcut = {(x[0], x[1]) for x in mv if x[3]}
        gone = [p for p in main_cut if p not in vcut]
        tot['main cuts gone'] = tot.get('main cuts gone', 0) + len(gone)
    print('TOTAL', tot)

main()
