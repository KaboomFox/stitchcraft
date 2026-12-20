"""The 7 typed texts of the text design set (qt09-15), the files run_ql.py sewed, read by one reader (bin/stitch-main
inspect): stitches, trims (threads to cut), thickest; ours sews one file (the lettering can't be moved), C's thickest is the
median of its 4 placements, as score_lp reads it. python3 -I typed.py LABEL... (sets/text/design-st-LABEL/sewn)."""
import os, re, statistics as st, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); T = '/home/claude/work/notes/quality-loop-work/sets/text'
def read(p):
    o = subprocess.run([f'{HERE}/bin/stitch-main', 'inspect', p], capture_output=True, text=True).stdout
    g = lambda pat: float(re.search(pat, o).group(1))
    return g(r'(\d+) stitches,'), g(r'(\d+) trims?\b'), g(r'thickest ([\d.]+) fills')
labels = sys.argv[1:]
print('| picture | ' + ' | '.join(f'{l} st / cut / thickest' for l in labels) + ' | C st / cut / thickest |')
print('|---|' + '---|' * (len(labels) + 1))
tot = {l: [] for l in labels + ['C']}
for n in range(9, 16):
    name = f'qt{n:02d}-typed'; cells = []
    for l in labels:
        r = read(f'{T}/design-st-{l}/sewn/{name}-main-0.pes'); tot[l].append(r); cells.append('%d / %d / %.2f' % r)
    c = [read(f'{T}/design-st-main/sewn/{name}-C-{k}.pes') for k in range(4)]
    r = (c[0][0], c[0][1], st.median(x[2] for x in c)); tot['C'].append(r); cells.append('%d / %d / %.2f' % r)
    print(f'| {name} | ' + ' | '.join(cells) + ' |')
print('| median | ' + ' | '.join('%d / %d / %.2f' % tuple(st.median(x[i] for x in tot[l]) for i in range(3)) for l in labels + ['C']) + ' |')
