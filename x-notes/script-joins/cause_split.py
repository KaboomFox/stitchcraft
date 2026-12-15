"""Where the thread at a corpus text's thickest spot comes from, by glyph and role.

python3 -I cause_split.py BIN LABEL IDX... [--env K=V]
Sews each corpus text (s5-corpus.json row IDX) with `stitch lettering` and SC_X_DUMP_PLAN, replays the engine's
thickness measure (letter-joins-work/causes.py raster, 4 grids 0.25 mm apart) and splits the thread of the
thickest window by glyph (the element id's root, a glyph's parts share it) and role. Rows: out/LABEL/IDX.json.
"""
import json, math, os, re, subprocess, sys
import numpy as np
sys.path.insert(0, '/home/claude/work/notes/letter-joins-work')
import causes as K

HERE = os.path.dirname(os.path.abspath(__file__))
CORPUS = '/root/.cache/stitchcraft/corpus'
ROWS = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))


def glyph_of(eid):
    # ids of a glyph's parts: the glyph's own id, then numbered ones "<id>-2" ...
    return re.sub(r'(#\d+)+$', '', eid) if eid else '?'


def split_glyph(f, keys, d):
    by = {}
    for key, v in zip(keys, f):
        if v <= 0: continue
        el, role = key
        eid = d['elements'][el] if el is not None and el < len(d['elements']) else None
        g = glyph_of(eid)
        by.setdefault(g, {}).setdefault(role, 0.0)
        by[g][role] += v
    return by


def analyse(d):
    grids = []
    for shift in K.SHIFTS:
        cx, cy, kk, ll, keys, origin = K.raster(d, shift)
        x0, y0 = cx.min(), cy.min()
        W, H = cx.max() - x0 + 2, cy.max() - y0 + 2
        per = np.zeros((len(keys), W, H))
        np.add.at(per, (kk, cx - x0, cy - y0), ll)
        win = (per[:, :-1, :-1] + per[:, 1:, :-1] + per[:, :-1, 1:] + per[:, 1:, 1:]) * K.ROWS
        total = win.sum(0)
        i, j = np.unravel_index(np.argmax(total), total.shape)
        by = split_glyph(win[:, i, j], keys, d)
        at = (origin[0] + (i + x0 + 1) * K.CELL, origin[1] + (j + y0 + 1) * K.CELL)
        tops = sorted(((sum(v for r, v in roles.items() if r == 'Top'), g) for g, roles in by.items()), reverse=True)
        own = tops[0][1] if tops else None
        other_top = sum(t for t, g in tops[1:])
        roles = {}
        for g, rs in by.items():
            for r, v in rs.items():
                if r == 'Top':
                    roles['own glyph top' if g == own else 'other glyph top'] = roles.get('own glyph top' if g == own else 'other glyph top', 0) + v
                else:
                    roles[r.lower()] = roles.get(r.lower(), 0) + v
        grids.append({'max': float(total.max()), 'at': at, 'glyphs': {g: {r: round(v, 3) for r, v in rs.items()} for g, rs in by.items()},
                      'roles': {r: round(v, 3) for r, v in roles.items()}, 'other_top': round(other_top, 3)})
    return grids


def main():
    a = sys.argv[1:]
    binp, label = a[0], a[1]; a = a[2:]
    env, idx = {}, []
    while a:
        x = a.pop(0)
        if x == '--env': k, v = a.pop(0).split('=', 1); env[k] = v
        else: idx.append(int(x))
    od = f'{HERE}/out/{label}'; os.makedirs(od, exist_ok=True)
    for i in idx:
        m = ROWS[i]
        dump, dst = f'{od}/{i:04d}.dump.json', f'{od}/{i:04d}.dst'
        r = subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', dst],
                           env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env), capture_output=True, text=True)
        d = json.load(open(dump))
        grids = analyse(d)
        info = subprocess.run([binp, 'inspect', dst], capture_output=True, text=True).stdout
        g = re.search(r'thickest ([\d.]+) fills', info)
        row = {'i': i, 'font': os.path.basename(m['font']), 'h': m['h'], 'text': m['text'], 'engine': (d.get('engine') or {}).get('fills'),
               'inspect': float(g.group(1)) if g else None, 'elements': d['elements'], 'grids': grids,
               'median4': float(np.median([x['max'] for x in grids]))}
        json.dump(row, open(f'{od}/{i:04d}.json', 'w'), indent=1)
        print(f"{i} {row['font']} {m['h']}mm {m['text']}: inspect {row['inspect']} engine {row['engine']} med4 {row['median4']:.2f}")
        for n, x in enumerate(grids):
            print(f"  grid {n}: {x['max']:.2f} at ({x['at'][0]:.1f},{x['at'][1]:.1f})  roles {x['roles']}  glyphs {x['glyphs']}")


if __name__ == '__main__':
    main()
