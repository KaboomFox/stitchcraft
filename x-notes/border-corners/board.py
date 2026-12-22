"""The standard scoreboard's design rows, main (bw-main) | switch (bc-switch) | C, for the pictures whose files differ, and
the bands of gallery-work's fixed reading. python3 -I board.py"""
import json,os,sys,filecmp,glob
sys.path.insert(0,'/home/claude/work/notes/gallery-work'); import score_fixed as F
Q='/home/claude/work/notes/quality-loop-work/sets'; G='/home/claude/work/notes/gallery-work/sets'
K=[('thick','{:.2f}'),('stitches','{}'),('moves','{}'),('jumps_visible','{}'),('bare','{:.2f}'),('right','{:.1f}'),('longest','{:.2f}'),('past','{:.2f}'),('holes','{}')]
tn=[('moves',0),('jumps_visible',0),('thick',0),('bare',0),('right',0),('past',0),('holes',0)]
B=F.data_bands({k:[json.load(open(f)) for f in glob.glob(f'{G}/{k}/design/wrows/*.json')] for k in('logos','patches','text')},tn)
print('bands (95th percentile of the reading\'s own wobble):',{k:{a:round(b,2) for a,b in v.items()} for k,v in B.items()})
print('\n| picture | '+' | '.join(a for a,_ in K)+' | past a band, switch against main |\n|'+'---|'*(len(K)+2))
same=0; tot=0
for k in('logos','patches','text'):
    for f in sorted(os.listdir(f'{Q}/{k}/design-bc-switch/rows')):
        n=f[:-5]; tot+=1; s=lambda L,i:f'{Q}/{k}/design-{L}/sewn/{n}-main-{i}.pes'
        if all(filecmp.cmp(s('bw-main',i),s('bc-switch',i),shallow=False) for i in range(4)): same+=1; continue
        a=json.load(open(f'{Q}/{k}/design-bw-main/rows/{f}')); b=json.load(open(f'{Q}/{k}/design-bc-switch/rows/{f}')); r=[a['main'],b['main'],b['C']]
        worse=[]
        for key,band in B[k].items():
            x,y=r[0].get(key),r[1].get(key)
            if x is None or y is None or abs(y-x)<=band: continue
            better=(y<x) if key!='right' else (y>x); worse.append(f"{key} {'better' if better else 'WORSE'}")
        print(f'| {n} | '+' | '.join(' / '.join(fm.format(z[key]) if z.get(key) is not None else '-' for z in r) for key,fm in K)+f" | {', '.join(worse) or 'none'} |")
print(f'\nbyte for byte main at all 4 placements: {same} of {tot}')
