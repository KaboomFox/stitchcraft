"""Thickest rises and falls over all 1,455 corpus texts: python3 -I rise.py LABEL [BASE=main] [BASE2=rows]
Counts texts that change, rise / fall by more than 0.05 and 0.3 fills, the largest rise, over 2.5 and over 3.25, and texts
newly over 2.5 against BASE; by height. Prints a markdown table and the 12 most raised."""
import json, sys, collections
B = sys.argv[1]; A = sys.argv[2] if len(sys.argv) > 2 else 'main'
a = json.load(open(f'corpus/{A}.json')); b = json.load(open(f'corpus/{B}.json'))
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
fam = lambda i: rows[i]['font'].split('/')[-1].rsplit('.', 1)[0]
print(f'| {B} vs {A} | changed | rise / fall > 0.05 | rise / fall > 0.3 | largest rise | over 2.5 {A} / {B} | newly over 2.5 | over 3.25 {A} / {B} |')
print('|---|---:|---:|---:|---:|---:|---:|---:|')
def line(name, ids):
    ch = [i for i in ids if a[i]['hash'] != b[i]['hash']]
    d = {i: b[i]['thick'] - a[i]['thick'] for i in ids}
    r05 = sum(d[i] > 0.05 for i in ids); f05 = sum(d[i] < -0.05 for i in ids)
    r3 = sum(d[i] > 0.3 for i in ids); f3 = sum(d[i] < -0.3 for i in ids)
    big = max(d.values()) if d else 0
    o25 = (sum(a[i]['thick'] > 2.5 for i in ids), sum(b[i]['thick'] > 2.5 for i in ids))
    new25 = sum(b[i]['thick'] > 2.5 and a[i]['thick'] <= 2.5 for i in ids)
    o325 = (sum(a[i]['thick'] > 3.25 for i in ids), sum(b[i]['thick'] > 3.25 for i in ids))
    print(f'| {name} | {len(ch)} | {r05} / {f05} | {r3} / {f3} | {big:+.2f} | {o25[0]} / {o25[1]} | {new25} | {o325[0]} / {o325[1]} |')
byh = collections.defaultdict(list)
for i, m in enumerate(rows): byh[m['h']].append(i)
for h in sorted(byh): line(f'{h} mm', byh[h])
line('all', list(range(len(rows))))
up = sorted(range(len(rows)), key=lambda i: b[i]['thick'] - a[i]['thick'], reverse=True)[:12]
print('\nmost raised:', ', '.join(f"{i} {fam(i)} {rows[i]['h']} {rows[i]['text']} {a[i]['thick']:.2f}->{b[i]['thick']:.2f}" for i in up))
print('newly over 2.5:', ', '.join(f"{i} {fam(i)} {rows[i]['h']} {rows[i]['text']} {a[i]['thick']:.2f}->{b[i]['thick']:.2f}" for i in range(len(rows)) if b[i]['thick'] > 2.5 and a[i]['thick'] <= 2.5))
