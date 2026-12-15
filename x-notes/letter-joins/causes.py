"""Where the thread of the thickest spots comes from (x/letter-joins, step 1).

python3 -I causes.py BIN LABEL [--set K=V ...] [--env K=V ...] [names...]
Sews each design picture of logos and text (typed ones by `stitch lettering`) with SC_X_DUMP_PLAN set, replays the
engine's thickness measure on the dumped stitches per element and role, checks its maximum against the engine's own
reading, and splits the thread at every spot of THICK fills or more by cause. Rows: out/LABEL/NAME.json (resumable).
"""
import json, math, os, subprocess, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
QL = os.environ.get('QL_SETS') or os.path.join(HERE, '..', 'quality-loop-work', 'sets')
KINDS = tuple(os.environ.get('CAUSE_KINDS', 'logos,text').split(','))
CELL, THREAD, ROWS, Q = 0.5, 0.4, 0.25, 0.1
THICK = 3.0          # the before/after sheet's "thick" (fabric::THICK_FILLS)
SATIN_TOP = 1.25     # one satin column's top stitches, 2 to 0.4 mm


def pictures(want):
    for kind in KINDS:
        for m in json.load(open(f'{QL}/{kind}/design/set.json')):
            if want and m['name'] not in want:
                continue
            yield kind, m


def sew(binp, kind, m, sets, env, dump, pes):
    e = dict(os.environ, SC_X_DUMP_PLAN=dump, **env)
    extra = [x for kv in sets for x in ('--set', kv)]
    if m.get('typed'):
        L = m['letter']
        cmd = [binp, 'lettering', L['words'], '--font', L['font'], '--height', str(L['height']), *extra, '-o', pes]
    else:
        cmd = [binp, 'plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto', *(['--style', 'photo'] if m.get('traced') else []), *extra, '-o', pes]
    r = subprocess.run(cmd, env=e, capture_output=True, text=True, timeout=900)
    return r.returncode, r.stdout + r.stderr


def raster(d, shift=(0.0, 0.0)):
    """Lane steps of every sewn stitch: arrays cell x, cell y, key index, thread length; keys (element, role)."""
    sewn = d['sewn']
    ox, oy = d.get('origin') or ((sewn[0][4], sewn[0][5]) if sewn else (0, 0))
    keys, kix = [], {}
    placed = []
    for s in sewn:
        placed.append(tuple(round(round((v - o) * 1e6) / 1e6 * 10) / 10 for v, o in zip(s[4:8], (ox, oy, ox, oy))))
    minx = min(min(p[0], p[2]) for p in placed) if placed else 0.0
    miny = min(min(p[1], p[3]) for p in placed) if placed else 0.0
    cx, cy, kk, ll = [], [], [], []
    for s, (x0, y0, x1, y1) in zip(sewn, placed):
        k = (s[1], s[2])
        if k not in kix:
            kix[k] = len(keys); keys.append(k)
        L = math.hypot(x1 - x0, y1 - y0)
        if L <= 0:
            continue
        n = max(1, math.ceil(L / CELL))
        nx, ny = -(y1 - y0) / L * THREAD / 4, (x1 - x0) / L * THREAD / 4
        for i in range(n):
            t = (i + 0.5) / n
            mx, my = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            for sgn in (1, -1):
                cx.append(math.floor((mx + sgn * nx - minx + shift[0]) / CELL) + 1); cy.append(math.floor((my + sgn * ny - miny + shift[1]) / CELL) + 1)
                kk.append(kix[k]); ll.append(L / n / 2)
    return np.array(cx), np.array(cy), np.array(kk), np.array(ll), keys, (ox + minx - CELL, oy + miny - CELL)


NOMINAL = {'satin': 1.25, 'fill': 1.0}
SHIFTS = [(0.0, 0.0), (0.25, 0.0), (0.0, 0.25), (0.25, 0.25)]


def shapes(d):
    """Each element's family by its own top stitches: the share of stitches that reverse (turn over 150 degrees)."""
    seq = {}
    for s in d['sewn']:
        if s[2] == 'Top' and s[1] is not None:
            seq.setdefault(s[1], []).append((s[6] - s[4], s[7] - s[5]))
    fam = {}
    for el, v in seq.items():
        rev = n = 0
        for (ax, ay), (bx, by) in zip(v, v[1:]):
            la, lb = math.hypot(ax, ay), math.hypot(bx, by)
            if la < 1e-6 or lb < 1e-6: continue
            n += 1; rev += (ax * bx + ay * by) / la / lb < -0.866
        r = rev / n if n else 0.0
        fam[el] = 'satin' if r > 0.6 else 'fill' if r > 0.04 else 'run'
    return fam


def kind_of(key, d):
    el, role = key
    eid = d['elements'][el] if el is not None and el < len(d['elements']) else None
    st = (d['kinds'].get(eid) or {}).get('stitch') or ''
    fam = 'satin' if 'Satin' in st else 'fill' if 'Tatami' in st or 'Fill' in st else d['_fam'].get(el, 'run')
    return fam, role, False, eid


def split(f, keys, d):
    """The thread of one window, f per key, split by cause, in fills."""
    row = {}
    add = lambda c, v: row.__setitem__(c, row.get(c, 0.0) + v)
    tops = {'satin': {}, 'fill': {}}
    for key, v in zip(keys, f):
        if v <= 0:
            continue
        fam, role, glyph, eid = kind_of(key, d)
        if role == 'Lock': add('lock', v)
        elif role == 'Travel': add('travel', v)
        elif role == 'Underlay':
            add('base layer' if eid and 'base' in eid.lower() else f'underlay of {fam}', v)
        elif fam in tops: tops[fam][key[0]] = tops[fam].get(key[0], 0.0) + v
        else: add(f'{fam} top', v)
    st = sorted(tops['satin'].values(), reverse=True); ft = sorted(tops['fill'].values(), reverse=True)
    # the one layer: the element with the most top thread here, up to its nominal
    cands = ([('satin', st[0])] if st else []) + ([('fill', ft[0])] if ft else [])
    first = max(cands, key=lambda x: x[1], default=None)
    for fam, vals in (('satin', st), ('fill', ft)):
        if not vals: continue
        own = vals[0]
        if first and first[0] == fam:
            add('one layer', min(own, NOMINAL[fam])); add(f'{fam} doubled in itself', max(own - NOMINAL[fam], 0.0)); rest = vals[1:]
        else:
            rest = vals
        add(f'other {fam} elements on it', sum(rest))
    row['satin columns here'] = sum(1 for v in st if v >= 0.3)
    return row


def analyse(d):
    d['_fam'] = shapes(d)
    out = {'engine': (d.get('engine') or {}).get('fills'), 'grids': []}
    for shift in SHIFTS:
        cx, cy, kk, ll, keys, origin = raster(d, shift)
        if len(cx) == 0:
            return None
        x0, y0 = cx.min(), cy.min()
        W, H = cx.max() - x0 + 2, cy.max() - y0 + 2
        per = np.zeros((len(keys), W, H))
        np.add.at(per, (kk, cx - x0, cy - y0), ll)
        win = (per[:, :-1, :-1] + per[:, 1:, :-1] + per[:, :-1, 1:] + per[:, 1:, 1:]) * ROWS
        total = win.sum(0)
        i, j = np.unravel_index(np.argmax(total), total.shape)
        g = {'max': float(total.max()), 'thickest': split(win[:, i, j], keys, d)}
        acc, n = {}, 0
        for i, j in np.argwhere(total >= THICK):
            n += 1
            for c, v in split(win[:, i, j], keys, d).items():
                acc[c] = acc.get(c, 0.0) + v
        g['thick_spots'] = n; g['thick_sum'] = acc
        out['grids'].append(g)
    out['max'] = out['grids'][0]['max']
    out['median4'] = float(np.median([g['max'] for g in out['grids']]))
    return out


def main():
    a = sys.argv[1:]
    binp, label = a[0], a[1]; a = a[2:]
    sets, env, want = [], {}, []
    while a:
        x = a.pop(0)
        if x == '--set': sets.append(a.pop(0))
        elif x == '--env': k, v = a.pop(0).split('=', 1); env[k] = v
        else: want.append(x)
    od = f'{HERE}/out/{label}'; os.makedirs(od, exist_ok=True)
    for kind, m in pictures(want):
        f = f"{od}/{m['name']}.json"
        if os.path.exists(f):
            continue
        dump, pes = f"{od}/{m['name']}.dump.json", f"{od}/{m['name']}.pes"
        code, said = sew(binp, kind, m, sets, env, dump, pes)
        row = {'name': m['name'], 'kind': kind, 'typed': bool(m.get('typed')), 'exit': code}
        if code == 0 and os.path.exists(dump):
            d = json.load(open(dump))
            row.update(analyse(d) or {})
            row['stitches'] = len(d['sewn'])
            roles = {}
            for st in d['sewn']: roles[st[2]] = roles.get(st[2], 0) + 1
            row['roles'] = roles
            # lock groups: runs of Lock stitches one after another, and their thread
            groups, prev, lthread = 0, None, 0.0
            for st in d['sewn']:
                if st[2] == 'Lock':
                    lthread += math.hypot(st[6] - st[4], st[7] - st[5])
                    if prev != 'Lock': groups += 1
                prev = st[2]
            row['lock_groups'] = groups; row['lock_thread_mm'] = lthread
            os.remove(dump)
            info = subprocess.run([binp, 'inspect', pes], capture_output=True, text=True).stdout
            import re
            g = re.search(r'thickest ([\d.]+) fills', info)
            row['inspect'] = float(g.group(1)) if g else None
        else:
            row['said'] = said[-500:]
        json.dump(row, open(f, 'w'), indent=1)
        t = row['grids'][0]['thickest'] if row.get('grids') else {}
        print(m['name'], code, f"max {row.get('max', 0):.2f} med4 {row.get('median4', 0):.2f} engine {row.get('engine') or 0:.2f} inspect {row.get('inspect')}", {k: round(float(v), 2) for k, v in t.items() if v}, flush=True)


if __name__ == '__main__':
    main()
