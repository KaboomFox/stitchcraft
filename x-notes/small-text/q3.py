"""Question 3 (locks on rows): where a glyph's tie-in and tie-off lie, ours and C's, on q1's 30 texts.
python3 -I q3.py BIN LABEL [VAR=VALUE...]

Ours from the plan dump: lock stitches per text, how many lie on the glyph's own top rows (both ends within 0.25 mm of
a top stitch of the same piece), how many run along the rows (within 20 degrees of x) and the thread they carry at the
thickest window (cause_split's 4 grids, the grid with the most thread). C from its DST: the lock-like stitches at each
end of a run (roles.py's reading), and whether they lie along x. Writes q3-LABEL.json."""
import json, math, os, subprocess, sys, statistics as st
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE); sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import q1, cause_split as X, roles as R, cut_sheets as CS
QL = '/home/claude/work/notes/quality-loop-work'


def seg_dist(p, a, b):
    ax, ay = b[0] - a[0], b[1] - a[1]; L = ax * ax + ay * ay
    t = 0 if L == 0 else max(0, min(1, ((p[0] - a[0]) * ax + (p[1] - a[1]) * ay) / L))
    return math.dist(p, (a[0] + t * ax, a[1] + t * ay))


def along(a, b):
    dx, dy = abs(b[0] - a[0]), abs(b[1] - a[1])
    return dx > 0 and dy <= dx * math.tan(math.radians(20))


def c_locks(i):
    seg = CS.read(f'{QL}/corpus-look/c/{i:04d}.dst'); rs, cur = [], []
    for s in seg:
        if s[4]:
            if cur: rs.append(cur); cur = []
        else: cur.append(((s[0] / 10, s[1] / 10), (s[2] / 10, s[3] / 10)))
    if cur: rs.append(cur)
    n_lock = n_along = 0
    for r in rs:
        n = len(r); a = 0
        while a < min(6, n) and math.dist(*r[a]) <= 0.6: a += 1
        b = 0
        while b < min(6, n - a) and math.dist(*r[n - 1 - b]) <= 0.6: b += 1
        ends = r[:a] + r[n - b:]
        n_lock += len(ends); n_along += sum(1 for p, q in ends if along(p, q))
    return n_lock, n_along, len(rs)


def main():
    binp, label = sys.argv[1], sys.argv[2]
    env_extra = dict(kv.split('=', 1) for kv in sys.argv[3:])
    od = f'{HERE}/out/q3-{label}'; os.makedirs(od, exist_ok=True)
    res = []
    for r in q1.pick():
        i = r['i']; m = q1.ROWS[i]; dump, dst = f'{od}/{i:04d}.dump.json', f'{od}/{i:04d}.dst'
        subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(q1.CORPUS, m['font']), '--height', str(m['h']), '-o', dst],
                       env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env_extra), capture_output=True)
        d = json.load(open(dump)); os.remove(dump)
        top = {}
        for s in d['sewn']:
            if s[2] == 'Top': top.setdefault(s[1], []).append(((s[4], s[5]), (s[6], s[7])))
        locks = [((s[4], s[5]), (s[6], s[7]), s[1]) for s in d['sewn'] if s[2] == 'Lock']
        on_rows = sum(1 for a, b, e in locks if all(min((seg_dist(p, *t) for t in top.get(e, [])), default=9) <= 0.25 for p in (a, b)))
        n_along = sum(1 for a, b, e in locks if along(a, b))
        grids = X.analyse(d); g0 = max(grids, key=lambda g: g['max'])
        cl, ca, cr = c_locks(i)
        res.append(dict(i=i, fam=r['fam'], h=r['h'], text=r['text'], locks=len(locks), on_rows=on_rows, along=n_along,
                        thick=g0['max'], thick_lock=g0['roles'].get('lock', 0), thick_roles=g0['roles'], c_locks=cl, c_along=ca, c_runs=cr))
    json.dump(res, open(f'{HERE}/q3-{label}.json', 'w'), indent=1)
    med = lambda k: st.median(x[k] for x in res)
    print(f'{label}: lock stitches/text {med("locks")}, on own rows {med("on_rows")}, along the rows {med("along")}; '
          f'thickest {med("thick"):.2f} fills, locks there {med("thick_lock"):.2f} (mean {st.mean(x["thick_lock"] for x in res):.2f}, '
          f'texts with lock thread at the thickest window {sum(1 for x in res if x["thick_lock"] > 0)}/{len(res)}) | '
          f'C lock-like end stitches/text {med("c_locks")}, along x {med("c_along")}')
    for h in (4, 5):
        sub = [x for x in res if x['h'] == h]
        print(f'  {h} mm: locks {st.median(x["locks"] for x in sub)} C {st.median(x["c_locks"] for x in sub)}; thickest {st.median(x["thick"] for x in sub):.2f}, '
              f'locks there {st.median(x["thick_lock"] for x in sub):.2f}')


if __name__ == '__main__':
    main()
