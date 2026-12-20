"""Table of q1sets.py rows: python3 -I q1table.py LABEL > FILE.md. Board numbers from sets/KIND/design-st-main/rows."""
import json, sys, glob, os
L = sys.argv[1]; QL = '/home/claude/work/notes/quality-loop-work/sets'
def short(c):
    return {'rows piece of lettering': 'rows/letters', 'rows piece of drawing': 'rows/drawing', 'rows piece of border': 'rows/border',
            'fill of lettering': 'fill/letters', 'fill of drawing': 'fill/drawing', 'satin of border': 'satin/border', 'satin of drawing': 'satin/drawing',
            'run of drawing': 'run/drawing', 'run of lettering': 'run/letters', 'fill of border': 'fill/border', 'satin of lettering': 'satin/letters',
            'travel in fill of lettering': 'travel/letters', 'travel in fill of drawing': 'travel/drawing', 'lock-like': 'lock', 'underlay': 'underlay/base'}.get(c, c)
tally = {}
for kind in ('logos', 'patches'):
    print(f'\n### {kind}\n\n| picture | board thickest main / C | ours: spot on text, the window by what made it (fills) | maker | C: spot on text, by what made it |')
    print('|---|---|---|---|---|')
    for f in sorted(glob.glob(f'out/q1s-{L}/*.json')):
        if f.endswith('.dump.json'): continue
        r = json.load(open(f))
        if r['kind'] != kind: continue
        b = json.load(open(f"{QL}/{kind}/design-st-main/rows/{r['name']}.json"))
        tm, tc = b['main']['thick'], b['C']['thick']; beh = ' **behind**' if tm - tc > 0.30 else (' ahead' if tc - tm > 0.30 else '')
        o = r['ours']; tops = {c: v for c, v in o['by_cat'].items() if c not in ('lock', 'underlay', 'travel')}
        maker = max(tops, key=tops.get) if tops else '?'
        n2 = o['tops_over_0.3']
        mk = short(maker) + (' + other element' if n2 > 1 else '') + (' + locks' if o['by_cat'].get('lock', 0) >= 0.3 else '') + (' + underlay/base' if o['by_cat'].get('underlay', 0) >= 0.3 else '')
        tally.setdefault(kind, {}).setdefault(short(maker), []).append(r['name'] + ('*' if beh.strip() == '**behind**' else ''))
        c = r.get('C', {})
        fo = lambda d: ', '.join(f"{short(k)} {v:.2f}" for k, v in sorted(d.items(), key=lambda kv: -kv[1]) if v >= 0.05)
        print(f"| {r['name']} | {tm:.2f} / {tc:.2f}{beh} | {'text' if o['spot_on_text'] else 'not text'}; {fo(o['by_cat'])} (= {o['most']:.2f}) | {mk} | {'text' if c.get('spot_on_text') else 'not text'}; {fo(c.get('by_cat', {}))} (= {c.get('most', 0):.2f}) |")
print('\n### the maker of the spot (largest top thread there; * behind C on the board)\n')
for kind, t in tally.items():
    for m, names in sorted(t.items(), key=lambda kv: -len(kv[1])):
        print(f"- {kind}, {m}: {len(names)} ({', '.join(names)})")
