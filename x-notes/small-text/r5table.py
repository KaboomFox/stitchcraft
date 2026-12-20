"""Round 5 tables (r5table.py, from r4table.py) from the scorer's rows (design sets only): python3 -I r5table.py > r5-table.md
Labels: st-main (main), st-eb (round 3 ends,best), st4-ba (best,all), st4-eba (ends,best,all). Per kind: ahead / level /
behind C with the scorer's level bands (logo-patch-work/board_lp.py), medians; per picture against main: thickest
rises / falls by more than 0.1 and 0.3, threads to cut and visible jumps above main's by more than 1, bare cloth up or
down by more than its band (0.5 points), and how many of ours' files are byte for byte main's (all 4 placements)."""
import hashlib, json, os, sys
import numpy as np
sys.path.insert(0, '/home/claude/work/notes/logo-patch-work')
os.environ.setdefault('LP_MAIN', '/home/claude/work/notes/thin-parts-proof-work/styles/bin/stitch-main')
import board_lp as B
QL = '/home/claude/work/notes/quality-loop-work/sets'
LABELS = [('st-main', 'main'), ('st4-eba', 'ends,best,all (r4)'), ('st5-ebn', 'ends,best,all,near')]
KEYS = [('thick', 'thickest'), ('stitches', 'stitches'), ('holes', 'needle holes'), ('moves', 'threads to cut'),
        ('jumps_visible', 'visible jumps'), ('bare', 'bare cloth %'), ('right', 'right thread on top %'), ('past', 'past the drawn edge mm'),
        ('small_bare', 'small text bare %'), ('small_wrong', 'small text wrong thread %')]
MEAS = {k: (b, band, fmt) for k, l, b, band, fmt in B.MEASURES}


sys.path.insert(0, '/home/claude/work/notes/quality-loop-work')
import cut_sheets as CS


def longest_jump(path):
    """The longest move between two sewn stitches of one thread across jumps, mm (placement 0's DST; a move across
    a colour change is left out)."""
    if not os.path.exists(path): return None
    best, last, inj = 0.0, None, False
    for x0, y0, x1, y1, j, block in CS.read(path):
        if j:
            inj = True
        else:
            if inj and last is not None and last[2] == block: best = max(best, ((x0 - last[0]) ** 2 + (y0 - last[1]) ** 2) ** 0.5 / 10)
            inj = False
            last = (x1, y1, block)
    return best


def lj(kind, label, name, who='main'):
    return longest_jump(f'{QL}/{kind}/design-{label}/sewn/{name}-{who}-0.dst')


def rows(kind, label):
    D = f'{QL}/{kind}/design-{label}'
    if not os.path.isdir(f'{D}/rows'): return None
    meta = json.load(open(f'{QL}/{kind}/design/set.json'))
    return {m['name']: json.load(open(f'{D}/rows/{m["name"]}.json')) for m in meta if os.path.exists(f'{D}/rows/{m["name"]}.json')}


def h(kind, label, name, k):
    p = f'{QL}/{kind}/design-{label}/sewn/{name}-main-{k}.pes'
    return hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.exists(p) else None


def main():
    for kind in ('logos', 'patches', 'text', 'images'):
        base = rows(kind, 'st-main')
        have = [(lab, name, rows(kind, lab)) for lab, name in LABELS]
        have = [(lab, name, r) for lab, name, r in have if r]
        if not base: continue
        names = sorted(base)
        print(f'\n### {kind} ({len(names)} design pictures)\n')
        print('| measure (ahead / level / behind C, median) | ' + ' | '.join(n for _, n, _ in have) + ' | C |')
        print('|---|' + '---|' * (len(have) + 1))
        for k, l in KEYS:
            better, band, fmt = MEAS[k]
            cells = []
            for lab, _, R in have:
                cs = [B.cmp(B.val(R[n]['main'], k), B.val(R[n]['C'], k), better, band) for n in names if n in R]
                vals = [B.val(R[n]['main'], k) for n in names if n in R and B.val(R[n]['main'], k) is not None]
                cells.append(f"{sum(c == 1 for c in cs)} / {sum(c == 0 for c in cs)} / {sum(c == -1 for c in cs)}, {fmt.format(float(np.median(vals))) if vals else '-'}")
            cv = [B.val(base[n]['C'], k) for n in names if B.val(base[n]['C'], k) is not None]
            print(f'| {l} | ' + ' | '.join(cells) + f" | {fmt.format(float(np.median(cv))) if cv else '-'} |")
        print('\nAgainst main, per picture:\n')
        print('| | ' + ' | '.join(n for lab, n, _ in have if lab != 'st-main') + ' |')
        print('|---|' + '---|' * (len(have) - 1))
        lines = {}
        for lab, _, R in have:
            if lab == 'st-main': continue
            d = lambda k: [(n, B.val(R[n]['main'], k), B.val(base[n]['main'], k)) for n in names if n in R and B.val(R[n]['main'], k) is not None and B.val(base[n]['main'], k) is not None]
            th = d('thick'); mv = d('moves'); jv = d('jumps_visible'); br = d('bare'); st = d('stitches')
            same = sum(1 for n in names if all(h(kind, lab, n, k) is not None and h(kind, lab, n, k) == h(kind, 'st-main', n, k) for k in range(4)))
            row = {
                'files byte for byte main (4 placements)': f'{same} of {len(names)}',
                'thickest rise > 0.1 / > 0.3': f"{sum(a - b > 0.1 for _, a, b in th)} / {sum(a - b > 0.3 for _, a, b in th)}",
                'thickest fall > 0.1 / > 0.3': f"{sum(b - a > 0.1 for _, a, b in th)} / {sum(b - a > 0.3 for _, a, b in th)}",
                'largest thickest rise (picture)': (lambda m: f'{m[1] - m[2]:+.2f} ({m[0]})')(max(th, key=lambda x: x[1] - x[2])) if th else '-',
                'threads to cut above main by > 1': f"{sum(a - b > 1 for _, a, b in mv)} (max {max((a - b for _, a, b in mv), default=0):+.0f})",
                'visible jumps above main by > 1': f"{sum(a - b > 1 for _, a, b in jv)} (max {max((a - b for _, a, b in jv), default=0):+.0f})",
                'bare up / down by > 0.5 (max up)': f"{sum(a - b > 0.5 for _, a, b in br)} / {sum(b - a > 0.5 for _, a, b in br)} ({max((a - b for _, a, b in br), default=0):+.2f})",
                'longest jump above main by > 1 mm (max)': (lambda v: f"{sum(a - b > 1 for a, b in v)} ({max((a - b for a, b in v), default=0):+.1f})")([(lj(kind, lab, n), lj(kind, 'st-main', n)) for n in names if lj(kind, lab, n) is not None and lj(kind, 'st-main', n) is not None]),
                'past the edge worse than main by > 0.1 mm': f"{sum(a - b > 0.1 for _, a, b in d('past'))}",
                'stitches, median change': f"{np.median([a - b for _, a, b in st]):+.0f}" if st else '-',
            }
            for k, v in row.items(): lines.setdefault(k, []).append(v)
        for k, v in lines.items(): print(f'| {k} | ' + ' | '.join(v) + ' |')
        # per picture thickest, for the pictures that change
        print('\nThickest per picture (main | ' + ' | '.join(n for lab, n, _ in have if lab != 'st-main') + ' | C), pictures whose files change:\n')
        for n in names:
            vals = [B.val(R[n]['main'], 'thick') if n in R else None for _, _, R in have]
            ch = any(h(kind, lab, n, 0) != h(kind, 'st-main', n, 0) for lab, _, _ in have if lab != 'st-main')
            if ch:
                g = lambda k, f: ' | '.join(f.format(B.val(R[n]['main'], k)) if n in R and B.val(R[n]['main'], k) is not None else '-' for _, _, R in have) + ' | C ' + (f.format(B.val(base[n]['C'], k)) if B.val(base[n]['C'], k) is not None else '-')
                ljs = ' | '.join(f'{lj(kind, lab, n):.1f}' if lj(kind, lab, n) is not None else '-' for lab, _, _ in have) + f" | C {lj(kind, 'st-main', n, 'C'):.1f}"
                print(f"- {n}: thickest {g('thick', '{:.2f}')}; cuts {g('moves', '{:.0f}')}; visible jumps {g('jumps_visible', '{:.0f}')}; past {g('past', '{:.2f}')}; bare {g('bare', '{:.2f}')}; longest jump mm {ljs}")


if __name__ == '__main__':
    main()
