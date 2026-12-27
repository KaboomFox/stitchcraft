"""N=6 AT=0 python3 like.py SET WAY..   WAY = BIN:switches (switches joined by +, none = the base). The width work's scorer against the ORIGINAL pictures, profile brother-pe800-5x7 (or PROFILE)"""
import sys, os, json
A = sys.argv[1:]; sys.argv = ['x']; sys.path[:0] = ['/home/claude/work/notes/likeness-work']
import likeness as LK
import numpy as np
O = '/home/claude/work/notes/threads-work/lk/'; [os.makedirs(O + d, exist_ok=True) for d in ('num', 'sewn', 'sheets')]; LK.O = O
P = os.environ.get('PROFILE', 'brother-pe800-5x7')
def way(w):
    b, _, x = w.partition(':'); n = w.replace(':', '-').replace('+', '-') + ('' if P == 'brother-pe800-5x7' else '@' + P)
    LK.WY[n] = dict(bin='/home/claude/work/notes/threads-work/bin/' + b, args=['-p', P], env=dict(SC_X_OVER=x.replace('+', ','))); return n
KEYS = ('area', 'differs', 'loose_seen', 'loose_weight', 'loose3', 'lost', 'lost_small', 'recoloured', 'shut', 'bare', 'stitches')
def table(sets, ws, st=1, at=0):
    o = {}; G = []
    for s in sets:
        os.environ['ONLY'] = ','.join(LK.names(s)[at::st]); r = LK.run(s, ws)
        for n, v in r.items(): o[s, n] = v
    G = [k for k in o if all(o[k].get(w) for w in ws)]; S = lambda w, k: sum(o[g][w][k] for g in G); g_ = lambda w, k: 100 * sum(o[g][w][k][1] for g in G) / max(1, sum(o[g][w][k][0] for g in G))
    chg = lambda w: sum(json.load(open(LK.sew(g[0], g[1], w) + '.json'))['color_changes'] for g in G); stp = lambda w: sum(json.load(open(LK.sew(g[0], g[1], w) + '.json'))['stops'] for g in G)
    thick = lambda w: sum(any(x['code'] == 'SC-W0913' and 'up to' in x['message'] and float(x['message'].split('up to ')[1].split()[0]) >= 4 for x in json.load(open(LK.sew(g[0], g[1], w) + '.json'))['diagnostics']) for g in G)
    print(f'{",".join(sets)}: {len(G)} of {len(o)} designs'); print('| way | score | better/worse | look % | thread seen mm | by contrast | threads 3 mm+ | lost | small lost | wrong colour | holes shut | gaps .5-1 % | 1-2 % | changes | stops | >=4 fills | stitches | bare |')
    for w in ws:
        sc = [LK.score(o[g][w]) for g in G]; s0 = [LK.score(o[g][ws[0]]) for g in G]; d = [(a - b) / max(2, .05 * b) for a, b in zip(sc, s0)]
        print(f"| {w} | {sum(sc):.0f} | {sum(x < -1 for x in d)}/{sum(x > 1 for x in d)} | {100 * S(w, 'differs') / S(w, 'area'):.2f} | {S(w, 'loose_seen'):.0f} | {S(w, 'loose_weight'):.0f} | {S(w, 'loose3')} | {S(w, 'lost')} | {S(w, 'lost_small')} | {S(w, 'recoloured')} | {S(w, 'shut')} | {g_(w, 'g1'):.1f} | {g_(w, 'g2'):.1f} | {chg(w)} | {stp(w)} | {thick(w)} | {S(w, 'stitches')} | {S(w, 'bare'):.1f} |", flush=True)
    return o, G
if __name__ == '__main__':
    ws = [way(w) for w in A[1:]]; o, G = table(A[0].split(','), ws, int(os.environ.get('N', 1)), int(os.environ.get('AT', 0)))
    if os.environ.get('V'):
        for g in G: print(g[0], g[1], ' '.join(f"{LK.score(o[g][w]):.0f}" for w in ws))
