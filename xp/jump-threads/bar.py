import json, sys
d = json.load(open(sys.argv[1])); labs = sys.argv[2:]
for lab in labs:
    ok = sum(o[lab]['sum'] <= o['C']['sum'] and o[lab]['longest'] <= o['C']['longest'] + 2 for o in d.values())
    worse = [(n, round(o[lab]['sum'] - o['main']['sum'], 1), round(o[lab]['longest'] - o['main']['longest'], 1)) for n, o in d.items()
             if o[lab]['sum'] > o['main']['sum'] + 2 or o[lab]['longest'] > o['main']['longest'] + 2]
    print(lab, 'bar', ok, '/', len(d), '| worse than main (by >2 mm):', len(worse), worse)
