"""Question 2 (rows): how the needle points lie on rows, ours and C's, from DST files. python3 -I q2.py DIR [DIR...]
Each DIR holds NNNN.dst of ours (q1's out/q1-LABEL); C's are read for the same NNNN. Rows run along x in both (letters
sew at angle 0 here; checked by the share of stitches along x). A row is a stretch of stitches whose ends lie within
0.12 mm of one y; its length is its x extent, its points its needle points. Stitches between rows that rise more than
0.6 mm are travel across the rows. Lock-like stitches (6 or fewer of 0.6 mm or less at each end of a run) are left out."""
import json, math, os, sys, statistics as st, collections
sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import cut_sheets as CS
QL = '/home/claude/work/notes/quality-loop-work'


def runs(dst):
    seg = CS.read(dst); rs, cur = [], []
    for s in seg:
        if s[4]:
            if cur: rs.append(cur); cur = []
        else: cur.append(((s[0] / 10, s[1] / 10), (s[2] / 10, s[3] / 10)))
    if cur: rs.append(cur)
    out = []
    for r in rs:
        n = len(r); a = 0
        L = lambda s: math.dist(*s)
        while a < min(6, n) and L(r[a]) <= 0.6: a += 1
        b = 0
        while b < min(6, n - a) and L(r[n - 1 - b]) <= 0.6: b += 1
        out.append(r[a:n - b])
    return out


def rows_of(dst):
    rows, across, along_len = [], [], []
    for r in runs(dst):
        cur = None
        for (p, q) in r:
            if abs(q[1] - p[1]) <= 0.12 and abs(q[0] - p[0]) > 0:
                along_len.append(abs(q[0] - p[0]))
                if cur and abs(cur['y'] - p[1]) <= 0.12 and abs(cur['x'][-1] - p[0]) < 1e-6:
                    cur['x'].append(q[0])
                else:
                    if cur: rows.append(cur)
                    cur = dict(y=p[1], x=[p[0], q[0]])
            else:
                if cur: rows.append(cur); cur = None
                if abs(q[1] - p[1]) > 0.6: across.append(math.dist(p, q))
        if cur: rows.append(cur)
    return rows, across, along_len


def main():
    dirs = sys.argv[1:]
    for d in dirs + ['C']:
        src = dirs[0] if d == 'C' else d
        ids = sorted(int(f[:4]) for f in os.listdir(src) if f.endswith('.dst'))
        by = collections.defaultdict(list); acr = []; stitches = []; allrows = 0; pts_total = 0
        for i in ids:
            path = f'{QL}/corpus-look/c/{i:04d}.dst' if d == 'C' else f'{d}/{i:04d}.dst'
            rows, across, along = rows_of(path)
            acr.append(len(across)); stitches += along
            for r in rows:
                L = max(r['x']) - min(r['x']); k = len(r['x'])
                allrows += 1; pts_total += k
                by[min(int(L / 1.0), 6)].append(k)
        print(f"{os.path.basename(d)}: texts {len(ids)}, rows {allrows} ({allrows/len(ids):.0f}/text), needle points on rows {pts_total/len(ids):.0f}/text, "
              f"along-row stitch median {st.median(stitches):.2f} mm, mean {st.mean(stitches):.2f}, under 0.5 mm {sum(1 for s in stitches if s < 0.5)/len(ids):.1f}/text; "
              f"across >0.6 mm {st.median(acr)}/text median, {sum(acr)/len(ids):.1f} mean")
        print('   row length bucket (mm): rows, mean points per row:', ' '.join(f'{b}-{b+1}: {len(v)} {st.mean(v):.2f}' for b, v in sorted(by.items())))


if __name__ == '__main__':
    main()
