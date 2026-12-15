"""Where our extra stitches on plain faces come from (brief question 6; numbers only).

python3 -I roles.py BIN
30 same-face corpus texts of plain faces (15 at 4 mm, 15 at 8 mm, one per face and height). Ours: sewn with
SC_X_DUMP_PLAN, stitches and thread by the plan's role, and the thread at the thickest window by role
(cause_split). Both ours and C: the same reading of the DST file, the lock-like stitches at each end of a run
of needle stitches (up to 6 stitches of 0.6 mm or less, from a jump, a trim or the start, and before them),
and the rest. Writes roles.json and roles.md.
"""
import json, math, os, subprocess, sys, statistics as st
sys.path.insert(0, '/home/claude/work/notes/quality-loop-work'); sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cut_sheets as CS
import cause_split as X

HERE = os.path.dirname(os.path.abspath(__file__))
QL = '/home/claude/work/notes/quality-loop-work'
SCRIPT = {'Pacifico', 'Grand Hotel', 'MonteCarlo', 'Lobster Two', 'Sacramento', 'Kaushan Script', 'Reenie Beanie', 'Amita',
          'Jacquarda Bastarda 9', 'Jacquard 12', 'Jersey 15', 'Ojuju', 'Henny Penny', 'Shojumaru', 'Sancreek', 'Spicy Rice',
          'Limelight', 'Baumans', 'Abril Fatface', 'Gilda Display', 'Marcellus SC', 'IBM Plex Sans Arabic', 'Amiri'}


def pick():
    rows = json.load(open(f'{QL}/corpus-look/c-rows.json')); same = json.load(open(f'{QL}/corpus-look/c-same.json'))
    out = []
    for h in (4, 8):
        seen = set()
        for r in sorted(rows, key=lambda r: (r['fam'], r['font'], r['text'])):
            if r['h'] != h or r['fam'] in SCRIPT or r['fam'] in seen or not r['c'] or same[str(r['i'])] < 0.6: continue
            seen.add(r['fam']); out.append(r)
            if len(seen) == 15: break
    return out


def runs(dst):
    seg = CS.read(dst); rs, cur = [], []
    for s in seg:
        if s[4]:
            if cur: rs.append(cur); cur = []
        else: cur.append(math.hypot(s[2] - s[0], s[3] - s[1]) / 10)
    if cur: rs.append(cur)
    return rs


def dst_split(dst):
    rs = runs(dst); ends = rest = 0; ends_mm = rest_mm = 0.0
    for r in rs:
        n = len(r); a = 0
        while a < min(6, n) and r[a] <= 0.6: a += 1
        b = 0
        while b < min(6, n - a) and r[n - 1 - b] <= 0.6: b += 1
        ends += a + b; ends_mm += sum(r[:a]) + sum(r[n - b:])
        rest += n - a - b; rest_mm += sum(r[a:n - b])
    return dict(runs=len(rs), end_stitches=ends, end_mm=round(ends_mm, 1), rest=rest, rest_mm=round(rest_mm, 1))


def main():
    binp = sys.argv[1]; od = f'{HERE}/out/roles'; os.makedirs(od, exist_ok=True)
    res = []
    for r in pick():
        i = r['i']; m = X.ROWS[i]; dump, dst = f'{od}/{i:04d}.dump.json', f'{od}/{i:04d}.dst'
        subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(X.CORPUS, m['font']), '--height', str(m['h']), '-o', dst],
                       env=dict(os.environ, SC_X_DUMP_PLAN=dump), capture_output=True)
        d = json.load(open(dump)); roles, mm = {}, {}
        for s in d['sewn']:
            roles[s[2]] = roles.get(s[2], 0) + 1; mm[s[2]] = mm.get(s[2], 0) + math.hypot(s[6] - s[4], s[7] - s[5])
        grids = X.analyse(d)
        g0 = max(grids, key=lambda g: g['max'])
        res.append(dict(i=i, fam=r['fam'], h=r['h'], text=r['text'], ours_file=r['ours'], c_file=r['c'], roles=roles, roles_mm={k: round(v, 1) for k, v in mm.items()},
                        thick_roles=g0['roles'], ours_dst=dst_split(dst), c_dst=dst_split(f'{QL}/corpus-look/c/{i:04d}.dst')))
        os.remove(dump)
        print(i, r['fam'], r['h'], roles, res[-1]['ours_dst'], res[-1]['c_dst'], flush=True)
    json.dump(res, open(f'{HERE}/roles.json', 'w'), indent=1)


if __name__ == '__main__':
    main()
