"""Step 1's table: jumps within a colour, ours (main) and C, every design picture of the gallery (placement 0).

  python3 -I table1.py [label=DIR ...]    DIR holds NAME-main.dst; default columns: main and C from gallery/sewn.
Writes table1.md (or table-<labels>.md) and jumps.json beside this file."""
import csv, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import jumps
G = '/home/claude/work/notes/gallery-work/gallery'


def main():
    cols = [('main', f'{G}/sewn', 'main'), ('C', f'{G}/sewn', 'C')]
    extra = [a.split('=', 1) for a in sys.argv[1:]]
    if extra: cols = cols[:1] + [(lab, d, 'main') for lab, d in extra] + cols[1:]
    rows = list(csv.DictReader(open(f'{G}/index.csv'))); out = {}
    for r in rows:
        assert 'unseen' not in r['set_name']
        out[r['number']] = dict(name=r['set_name'], kind=r['kind'])
        for lab, d, who in cols:
            f = f"{d}/{r['set_name']}-{who}.dst"
            out[r['number']][lab] = jumps.measure(jumps.decode(f)) if os.path.exists(f) else None
    tag = '-'.join(lab for lab, _, _ in cols)
    json.dump(out, open(f'{HERE}/jumps-{tag}.json', 'w'))
    head = '| # | picture | ' + ' | '.join(f'{lab}: jumps / visible / longest / sum' for lab, _, _ in cols) + ' |'
    lines = [head, '|' + '---|' * (2 + len(cols))]
    tot = {lab: [0, 0, 0.0] for lab, _, _ in cols}
    for n, o in out.items():
        cells = []
        for lab, _, _ in cols:
            m = o[lab]
            if m is None: cells.append('-'); continue
            cells.append(f"{m['n']} / {m['visible']} / {m['longest']:.1f} / {m['sum']:.1f}")
            tot[lab][0] += m['n']; tot[lab][1] += m['visible']; tot[lab][2] += m['sum']
        lines.append(f"| {n} | {o['kind']} · {o['name']} | " + ' | '.join(cells) + ' |')
    lines.append('| all | | ' + ' | '.join(f'{t[0]} / {t[1]} / - / {t[2]:.0f}' for t in tot.values()) + ' |')
    open(f'{HERE}/table-{tag}.md', 'w').write('\n'.join(lines) + '\n')
    print('\n'.join(lines))


if __name__ == '__main__':
    main()
