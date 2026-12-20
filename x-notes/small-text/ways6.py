"""Round 6: ways kept on the design logos and patches (placement 0): python3 -I ways6.py
Fields of a way: most/cuts/end/stitches/start/cloth/face (end, start in tenths of a mm)."""
import glob, os, collections
def load(d):
    out = {}
    for f in glob.glob(f'{d}/*.log'):
        n = os.path.basename(f)[:-4]; last = {}
        for line in open(f):
            el, k, w = line.rstrip('\n').split('\t'); last[el] = (k, {a: tuple(float(x) for x in b.split('/')) for a, b in (p.split('=') for p in w.split())})
        out[n] = last
    return out
r4, r5, r6 = load('out/r4ways'), load('out/r5ways'), load('out/r6ways')
c = collections.Counter(); why = collections.Counter()
for n in r6:
    for el, (k, w) in r6[n].items():
        c[('kept', k)] += 1
        k5, w5 = r5[n].get(el, (None, {}))
        if k5 == 'main' and 'sections' in w5 and 'main' in w5:
            m, s = w5['main'], w5['sections']
            if s[1] > m[1] and s[0] < m[0] - 0.05 and s[4] > 10 and m[4] <= 10:
                c['round 5 refused for a cut move in'] += 1; c['  of them now sections'] += k == 'sections'
        k4, w4 = r4[n].get(el, (None, {}))
        if k4 == 'main' and 'sections' in w4 and 'main' in w4:
            m, s = w4['main'], w4['sections']
            if s[1] > m[1] and s[0] < m[0] - 0.05: c['round 4 refused (174)'] += 1; c['  of them now sections'.replace('them', 'the 174')] += k == 'sections'
        if k == 'main' and 'sections' in w and 'main' in w:
            m, s = w['main'], w['sections']
            if s[0] > m[0] + 0.05: why['sections thicker'] += 1
            elif s[1] > m[1]: why['a cut more' + (' (in)' if s[4] > 10 and m[4] <= 10 else '') + (' (out)' if s[2] > 10 and m[2] <= 10 else '')] += 1
            elif s[5] > 0.3 and s[5] > m[5] + 0.05: why['sewn move over cloth'] += 1
            elif s[6] > 1 and m[6] <= 1: why['move over a sewn face'] += 1
            elif s[2] > m[2] + 10: why['move out > main + 1 mm'] += 1
            else: why['other (a move cut where main sews it, tie-break)'] += 1
for k, v in sorted(c.items(), key=str): print(k, v)
for k, v in sorted(why.items()): print('main kept:', k, v)
