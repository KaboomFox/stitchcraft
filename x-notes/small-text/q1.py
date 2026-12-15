"""Question 1 (runs): the move from one letter to the next, ours and C's, on 30 plain same-face texts (15 faces at 4 mm,
15 at 5 mm). python3 -I q1.py BIN LABEL

Ours: sewn with SC_X_DUMP_PLAN; each needle point has its element (a piece: a letter or a dot). C: its DST needle
points, moved so the box of its needle points has the centre of ours, each given the piece of our nearest top point.
A move between pieces is where the piece changes and the new one holds for 3 points or more. For each move: the gap from
the last point of the piece left to the first of the piece reached, whether a jump or trim lies between (cut) or it is
sewn, and the least gap between the two pieces' top points (a stand-in for their outlines: row ends lie on the
outline, 0.2 mm past it with the pull). Writes q1-LABEL.json and prints medians."""
import json, math, os, subprocess, sys, statistics as st
sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import cut_sheets as CS
HERE = os.path.dirname(os.path.abspath(__file__))
QL = '/home/claude/work/notes/quality-loop-work'
CORPUS = '/root/.cache/stitchcraft/corpus'
ROWS = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
SCRIPT = {'Pacifico', 'Grand Hotel', 'MonteCarlo', 'Lobster Two', 'Sacramento', 'Kaushan Script', 'Reenie Beanie', 'Amita',
          'Jacquarda Bastarda 9', 'Jacquard 12', 'Jersey 15', 'Ojuju', 'Henny Penny', 'Shojumaru', 'Sancreek', 'Spicy Rice',
          'Limelight', 'Baumans', 'Abril Fatface', 'Gilda Display', 'Marcellus SC', 'IBM Plex Sans Arabic', 'Amiri'}


def pick(heights=(4, 5), per=15):
    rows = json.load(open(f'{QL}/corpus-look/c-rows.json')); same = json.load(open(f'{QL}/corpus-look/c-same.json'))
    out = []
    words = ('Sages', 'sass', 'camp')
    for h in heights:
        seen = set()
        for r in sorted(rows, key=lambda r: (r['fam'], r['font'], r['text'])):
            # The words taken in turn, face by face, so the 30 texts hold all 3 at each height.
            if r['h'] != h or r['fam'] in SCRIPT or r['fam'] in seen or not r['c'] or same[str(r['i'])] < 0.6: continue
            if r['text'] != words[(len(seen) + h) % 3]: continue
            seen.add(r['fam']); out.append(r)
            if len(seen) == per: break
    return out


def ours(binp, i, od, env_extra=None):
    m = ROWS[i]; dump, dst = f'{od}/{i:04d}.dump.json', f'{od}/{i:04d}.dst'
    env = dict(os.environ, SC_X_DUMP_PLAN=dump, **(env_extra or {}))
    subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(CORPUS, m['font']), '--height', str(m['h']), '-o', dst],
                   env=env, capture_output=True)
    d = json.load(open(dump)); os.remove(dump)
    # (point, piece, role, cut before): a cut where a stitch does not start where the one before ended.
    pts, prev = [], None
    for s in d['sewn']:
        a, b = (s[4], s[5]), (s[6], s[7])
        cut = prev is not None and math.dist(prev, a) > 1e-6
        if prev is None or cut: pts.append((a, s[1], s[2], cut))
        pts.append((b, s[1], s[2], False)); prev = b
    return pts, d


def c_points(i, centre):
    seg = CS.read(f'{QL}/corpus-look/c/{i:04d}.dst')
    pts, cut = [], False
    for x0, y0, x1, y1, jump, _ in seg:
        if jump: cut = True; continue
        if not pts or cut: pts.append(((x0 / 10, y0 / 10), cut))
        pts.append(((x1 / 10, y1 / 10), False)); cut = False
    xs = [p[0][0] for p in pts]; ys = [p[0][1] for p in pts]
    dx, dy = centre[0] - (min(xs) + max(xs)) / 2, centre[1] - (min(ys) + max(ys)) / 2
    return [((p[0] + dx, p[1] + dy), c) for p, c in pts]


def moves(seq):
    """seq: (point, piece, cut). The moves between pieces: (from piece, to piece, gap, cut between)."""
    out, cur, last, k = [], None, None, 0
    n = len(seq)
    while k < n:
        p, piece, cut = seq[k]
        if cur is None:
            cur, last, lastk = piece, p, k; k += 1; continue
        if piece != cur and all(seq[j][1] == piece for j in range(k, min(n, k + 3))):
            # the cut between: any cut from the last point of `cur` up to here
            cuts = any(seq[j][2] for j in range(lastk + 1, k + 1))
            out.append((cur, piece, math.dist(last, p), cuts))
            cur = piece
        if piece == cur: last, lastk = p, k
        k += 1
    return out


def main():
    binp, label = sys.argv[1], sys.argv[2]
    env_extra = dict(kv.split('=', 1) for kv in sys.argv[3:])
    od = f'{HERE}/out/q1-{label}'; os.makedirs(od, exist_ok=True)
    res = []
    for r in pick():
        i = r['i']
        pts, d = ours(binp, i, od, env_extra)
        top = {}
        for p, piece, role, _ in pts:
            if role == 'Top': top.setdefault(piece, []).append(p)
        allp = [p for p, *_ in pts]
        centre = ((min(p[0] for p in allp) + max(p[0] for p in allp)) / 2, (min(p[1] for p in allp) + max(p[1] for p in allp)) / 2)
        flat = [(q, k) for k, qs in top.items() for q in qs]
        near = lambda q: min(flat, key=lambda e: (e[0][0] - q[0]) ** 2 + (e[0][1] - q[1]) ** 2)
        cpts = c_points(i, centre)
        cseq = [(q, near(q)[1], c) for q, c in cpts]
        oseq = [(q, piece, cut) for q, piece, role, cut in pts if piece is not None]
        least = {}
        def least_gap(a, b):
            if (a, b) not in least:
                A, B = top.get(a, []), top.get(b, [])
                least[(a, b)] = min((math.dist(x, y) for x in A for y in B), default=float('nan'))
            return least[(a, b)]
        om = [(a, b, g, c, least_gap(a, b)) for a, b, g, c in moves(oseq)]
        cm = [(a, b, g, c, least_gap(a, b)) for a, b, g, c in moves(cseq)]
        fit = st.median(math.dist(q, near(q)[0]) for q, _ in cpts)
        res.append(dict(i=i, fam=r['fam'], h=r['h'], text=r['text'], ours=om, c=cm, c_fit_mm=round(fit, 3),
                        ours_runs=1 + sum(1 for *_, cut in oseq if cut), c_runs=1 + sum(1 for *_, c in cseq if c)))
        print(i, r['fam'], r['h'], r['text'], 'runs', res[-1]['ours_runs'], res[-1]['c_runs'], 'fit', round(fit, 2), flush=True)
    json.dump(res, open(f'{HERE}/q1-{label}.json', 'w'), indent=1)
    summary(res)


def summary(res):
    for who in ('ours', 'c'):
        ms = [m for r in res for m in r[who]]
        sewn = [m for m in ms if not m[3]]; cut = [m for m in ms if m[3]]
        print(f'{who}: moves {len(ms)}, sewn {len(sewn)}, cut {len(cut)}; median gap sewn {st.median([m[2] for m in sewn]) if sewn else 0:.2f}'
              f' cut {st.median([m[2] for m in cut]) if cut else 0:.2f}; least outline gap at its cuts {st.median([m[4] for m in cut]) if cut else 0:.2f}'
              f'; cuts where the least gap is <= 1 mm: {sum(1 for m in cut if m[4] <= 1.0)}')
    print('runs median ours', st.median(r['ours_runs'] for r in res), 'C', st.median(r['c_runs'] for r in res),
          '| mean ours', round(st.mean(r['ours_runs'] for r in res), 2), 'C', round(st.mean(r['c_runs'] for r in res), 2))
    for who in ('ours', 'c'):
        between = sum(1 for r in res for m in r[who] if m[3])
        runs = sum(r[f'{who}_runs'] - 1 for r in res)
        print(f'{who}: cuts in all {runs}, at a move between letters {between}, inside a letter {runs - between}')
    for h in sorted({r["h"] for r in res}):
        sub = [r for r in res if r['h'] == h]
        print(f'{h} mm: runs ours {st.median(r["ours_runs"] for r in sub)} C {st.median(r["c_runs"] for r in sub)}; '
              f'moves cut ours {sum(1 for r in sub for m in r["ours"] if m[3])}/{sum(len(r["ours"]) for r in sub)} '
              f'C {sum(1 for r in sub for m in r["c"] if m[3])}/{sum(len(r["c"]) for r in sub)}')


if __name__ == '__main__':
    main()
