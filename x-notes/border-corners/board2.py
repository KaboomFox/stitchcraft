"""The 11 changed designs on the standard scoreboard: main | v7 | new | C, new against main by the bands."""
import json,sys,glob
sys.path.insert(0,'/home/claude/work/notes/gallery-work'); import score_fixed as F
Q='/home/claude/work/notes/quality-loop-work/sets'; G='/home/claude/work/notes/gallery-work/sets'
K=[('thick','{:.2f}'),('stitches','{}'),('moves','{}'),('jumps_visible','{}'),('bare','{:.2f}'),('right','{:.1f}'),('longest','{:.2f}'),('past','{:.2f}'),('holes','{}')]
B=F.data_bands({k:[json.load(open(f)) for f in glob.glob(f'{G}/{k}/design/wrows/*.json')] for k in('logos','patches')},[(a,0) for a in('moves','jumps_visible','thick','bare','right','past','holes')])
print('main / v7 / new / C\n\n| picture | '+' | '.join(a for a,_ in K)+' | past a band, new against main |\n|'+'---|'*(len(K)+2))
for k in('logos','patches'):
    for f in sorted(glob.glob(f'{Q}/{k}/design-bc-new/rows/*.json')):
        n=f.split('/')[-1]; r=[json.load(open(f'{Q}/{k}/design-{L}/rows/{n}'))[w] for L,w in(('bw-main','main'),('bc-switch','main'),('bc-new','main'),('bc-new','C'))]; w=[]
        for key,b in B[k].items():
            x,y=r[0].get(key),r[2].get(key)
            if x is not None and y is not None and abs(y-x)>b: w.append(key+(' better' if ((y<x) if key!='right' else (y>x)) else ' WORSE'))
        print(f'| {n[:-5]} | '+' | '.join(' / '.join(fm.format(z[key]) if z.get(key) is not None else '-' for z in r) for key,fm in K)+f" | {', '.join(w) or 'none'} |")
