"""Round 2 pictures: main | order,hide | all | C (pictures2/Gnn-NAME.png) for every picture where order,hide and
all differ by more than 2 mm in the longest uncovered jump, and G26 G28 G54 G76 and the 7 typed texts."""
import csv, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import pics as P
P.J = json.load(open(f'{HERE}/jumps-main-oh-all-C.json'))
os.makedirs(f'{HERE}/pictures2', exist_ok=True); os.makedirs(f'{HERE}/prev2', exist_ok=True)
P.HERE_PREV = f'{HERE}/prev2'
want = {'G26', 'G28', 'G54', 'G76', 'G39', 'G40', 'G41', 'G42', 'G43', 'G44', 'G45'}
want |= {n for n, o in P.J.items() if abs(o['oh']['longest'] - o['all']['longest']) > 2}
_prev = P.prev
P.prev = lambda pes, png: _prev(pes, png.replace('/prev/', '/prev2/'))
for r in csv.DictReader(open(f'{P.G}/index.csv')):
    n, name = r['number'], r['set_name']
    if n not in want: continue
    cols = [('main', f'{HERE}/sewn/off5/{name}-main.pes', 'main'), ('order,hide', f'{HERE}/sewn/oh5/{name}-main.pes', 'oh'),
            ('all', f'{HERE}/sewn/all5/{name}-main.pes', 'all'), ('C', f'{P.G}/sewn/{name}-C.pes', 'C')]
    P.row(n, name, cols, 3000).save(f'{HERE}/pictures2/{n}-{name}.png'); print(n, flush=True)
print(sorted(want))
