"""Round 5: ways kept, round 4 (out/r4ways) against near (out/r5ways), design logos and patches, placement 0.
python3 -I ways5.py   Way fields: most/cuts/end/stitches[/start] (end, start in tenths of a mm)."""
import glob, os, collections
def load(d):
    out = {}
    for f in sorted(glob.glob(f'{d}/*.log')):
        n = os.path.basename(f)[:-4]; last = {}
        for line in open(f):
            el, kept, ways = line.rstrip('\n').split('\t')
            last[el] = (kept, {k: tuple(float(x) for x in v.split('/')) for k, v in (p.split('=') for p in ways.split())})
        out[n] = last
    return out
r4, r5 = load('out/r4ways'), load('out/r5ways')
kind = lambda n: 'patches' if n[:2] in ('dp', 'qp') else 'logos'
tot = collections.Counter(); refused = collections.Counter(); now = collections.Counter(); why5 = collections.Counter()
lst = []
for n in r5:
    for el, (kept, w) in r5[n].items():
        tot[(kind(n), kept)] += 1
        k4, w4 = r4.get(n, {}).get(el, (None, {}))
        if k4 == 'main' and 'sections' in w4 and 'main' in w4:
            m, s = w4['main'], w4['sections']
            if s[1] > m[1] and s[0] < m[0] - 0.05:
                refused[kind(n)] += 1
                if kept == 'sections': now[kind(n)] += 1
                lst.append((n, el, kept, w4['main'], w4['sections'], w.get('main'), w.get('sections')))
        if kept == 'main' and 'sections' in w and 'main' in w:
            m, s = w['main'], w['sections']
            cut_in = lambda t: len(t) > 4 and t[4] > 10
            if s[0] > m[0] + 0.05: why5[(kind(n), 'sections thicker by > 0.05')] += 1
            elif s[1] > m[1]: why5[(kind(n), 'a cut more' + (' (in)' if cut_in(s) and not cut_in(m) else '') + (' (out)' if s[2] > 10 and m[2] <= 10 else ''))] += 1
            elif len(s) > 4 and ((s[4] > 10 and m[4] <= 10) or (s[2] > 10 and m[2] <= 10)): why5[(kind(n), 'a move cut where main sews it (same cut count)')] += 1
            elif s[2] > m[2] + 10: why5[(kind(n), 'move out > main + 1 mm')] += 1
            else: why5[(kind(n), 'within 0.05: tie-break')] += 1
for k, v in sorted(tot.items()): print('kept', k, v)
for k, v in sorted(why5.items()): print('main kept:', k, v)
print('round 4 refused for a cut more:', dict(refused), 'now keep sections:', dict(now))
for n, el, kept, m4, s4, m5, s5 in lst:
    if n.startswith(('ql08', 'dl6', 'ql14')): print(' ', n, el, 'r4 main', m4, 'sections', s4, '| near kept', kept, 'main', m5, 'sections', s5)
