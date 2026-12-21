"""The standard board's readings for one switch setting, beside main's (gallery-work's wobble rows, read only):
stitches, threads to cut (moves), thickest (median of the scorer's 4 placements, `stitch inspect`), bare cloth %
(score_lp.align + colour_measures on placement 0, as the board reads it), and past the drawn edge is not read.

  nice -n 19 python3 -I board.py LABEL BIN SWITCH     -> boards/LABEL.json and boards/LABEL.md
Placement 0 is sewn/LABEL/NAME-main.pes (sew.py); placements 1-3 are sewn here into boards/LABEL/.
Design sets only; nothing under `unseen` is read. score_lp, run_ql and wobble are imported unchanged."""
import csv, json, os, sys, time
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
sys.path.insert(0, '/home/claude/work/notes/gallery-work')
import wobble                                   # imports gallery-work/env (no writes) and score_lp via run_ql
S = wobble.S; R = wobble.env.R
QL = '/home/claude/work/notes/quality-loop-work/sets'
GW = '/home/claude/work/notes/gallery-work/sets'
G = '/home/claude/work/notes/gallery-work/gallery/index.csv'


def use(kind):
    """S writes under OUR folder sets/KIND/design, whose svg/mask/typed link to quality-loop-work's (read only)."""
    src = f'{QL}/{kind}/design'; D = f'{HERE}/sets/{kind}/design'
    assert '/unseen' not in src
    os.makedirs(D, exist_ok=True)
    for sub in ('svg', 'mask', 'typed'):
        if os.path.isdir(f'{src}/{sub}') and not os.path.lexists(f'{D}/{sub}'): os.symlink(f'{src}/{sub}', f'{D}/{sub}')
    S.HERE = D; R.CUR['D'] = D
    return D, {m['name']: m for m in json.load(open(f'{src}/set.json'))}


def main():
    label, binp, sw = sys.argv[1], os.path.abspath(sys.argv[2]), sys.argv[3]
    os.environ['SC_X_JUMPS'] = sw; S.MAIN = binp
    out = f'{HERE}/boards/{label}'; os.makedirs(out, exist_ok=True)
    res = json.load(open(f'{HERE}/boards/{label}.json')) if os.path.exists(f'{HERE}/boards/{label}.json') else {}
    metas = {}
    for r in csv.DictReader(open(G)):
        num, name, kind = r['number'], r['set_name'], r['kind']
        if num in res: continue
        D, meta = use(kind); m = meta[name]; R.CUR['m'] = m; t = time.time()
        w = json.load(open(f'{GW}/{kind}/design/wrows/{name}.json'))['main']['A']
        thick = []
        pes0 = f'{HERE}/sewn/{label}/{name}-main.pes'
        for k, (dx, dy) in enumerate(S.OFFSETS):
            if k == 0: pes = pes0
            else:
                svg = S.placed(f'{D}/svg/{name}.svg', name, k, dx, dy); pes = f'{out}/{name}-main-{k}.pes'
                rc, log = R.sew('main', svg, pes, bool(m.get('traced'))); open(pes[:-4] + '.log', 'w').write(log)
                if rc != 0 or not os.path.exists(pes): thick.append(None); continue
            thick.append(S.inspect(pes)['thick'])
        lab, pal, cols = S.drawn(m); tmask = S.text_mask(m, lab.shape)
        r0 = wobble.read(pes0, 'main', m, lab, pal, cols, tmask)
        th = [x for x in thick if x is not None]; mth = [x['thick'] for x in w if x and x.get('thick') is not None]
        res[num] = dict(name=name, kind=kind,
                        switch=dict(stitches=r0['stitches'], moves=r0['moves'], bare=r0['bare'], thick=float(np.median(th)) if th else None, thick_all=thick),
                        main=dict(stitches=w[0]['stitches'], moves=w[0]['moves'], bare=w[0]['bare'], thick=float(np.median(mth)) if mth else None,
                                  thick_all=mth, wobble=(max(mth) - min(mth)) if mth else None))
        json.dump(res, open(f'{HERE}/boards/{label}.json', 'w'), indent=1)
        print(num, name, f'{time.time() - t:.0f}s', flush=True)
    table(label, res)


def table(label, res):
    L = ['| # | picture | stitches main / switch (%) | threads to cut main / switch | thickest main / switch (wobble) | bare % main / switch |', '|---|---|---|---|---|---|']
    for num, o in res.items():
        a, b = o['main'], o['switch']
        pct = (b['stitches'] - a['stitches']) / a['stitches'] * 100
        L.append(f"| {num} | {o['kind']} · {o['name']} | {a['stitches']:.0f} / {b['stitches']:.0f} ({pct:+.1f}) | {a['moves']:.0f} / {b['moves']:.0f} | "
                 f"{a['thick']:.2f} / {b['thick']:.2f} ({a['wobble']:.2f}) | {a['bare']:.2f} / {b['bare']:.2f} |")
    open(f'{HERE}/boards/{label}.md', 'w').write('\n'.join(L) + '\n')


if __name__ == '__main__':
    main()
