"""python3 -I table1.py WHO,WHO [detail] : medians by turn band and width band over every corner."""
import json,glob,sys,statistics as S,os
W='/home/claude/work/notes/border-corners-work'; whos=sys.argv[1].split(','); des={'dl3-arc-seal','dl7-hex-leaf','ql12-seal','ql13-badge-outline','dp1-round-stroke','dp3-rect-bigword','dp4-banner-smile','qp08-pill-two-lines','qp10-chamferedrectangle-motif-word','qp13-arcbanner-arcs','qp15-oval-motif-word'}
R={w:{os.path.basename(f)[:-5]:json.load(open(f)) for f in glob.glob(f'{W}/rows/{w}/*.json') if not f.endswith('.edge.json')} for w in whos}
names=sorted(set.intersection(*[set(n for n,r in R[w].items() if 'error' not in r) for w in whos]))
bands=[(28,50),(50,70),(70,100),(100,128),(128,181)]; K=('thick','holes','longest','bare','pbare','out','past')
def cell(cs): return ' / '.join(f"{S.median(c[k] for c in cs):.{0 if k=='holes' else 2 if k in('thick','past') else 1}f}" for k in K)
def tab(title,sel):
    print(f'\n**{title}** (median: thickest fills / holes in 1 mm2 / longest mm / bare % / bare % after a 0.3 mm pull / outside mm2 / past mm)\n'); print('| turn | width | corners | '+' | '.join(whos)+' |'); print('|---|---|---|'+'---|'*len(whos))
    for lo,hi in bands:
        for wl,wh in ((1,2),(2,3.2),(3.2,9)):
            ks=[(n,i) for n in names if sel(n) for i,c in enumerate(R[whos[0]][n]['corners']) if lo<=c['turn']<hi and wl<c['width']<=wh]
            if ks: print(f'| {lo}-{hi-1 if hi<181 else 180} | {wl}-{wh if wh<9 else 5} | {len(ks)} | '+' | '.join(cell([R[w][n]['corners'][i] for n,i in ks]) for w in whos)+' |')
    if not any(sel(n) for n in names): print('none'); return
    ks=[(n,i) for n in names if sel(n) for i in range(len(R[whos[0]][n]['corners']))]
    print(f'| all | all | {len(ks)} | '+' | '.join(cell([R[w][n]['corners'][i] for n,i in ks]) for w in whos)+' |')
    print(f'| over 3.25 fills | | {len(ks)} | '+' | '.join(str(sum(R[w][n]['corners'][i]['thick']>3.25 for n,i in ks)) for w in whos)+' |')
    print(f'| most fills / holes | | {len(ks)} | '+' | '.join(f"{max(R[w][n]['corners'][i]['thick'] for n,i in ks)} / {max(R[w][n]['corners'][i]['holes'] for n,i in ks)}" for w in whos)+' |')
if __name__=='__main__':
    tab('design pictures',lambda n:n in des); tab('drawn shapes, no ground',lambda n:n not in des and not n.startswith('patch')); tab('patch outlines with a ground',lambda n:n.startswith('patch'))
    print('\n**start and end of the border** (thickest within a width of it / 95th percentile of the rest of the border, fills)\n'); print('| picture | width | '+' | '.join(whos)+' |'); print('|---|---|'+'---|'*len(whos))
    for n in names:
        if n in des or 'full' in sys.argv: print(f"| {n} | {R[whos[0]][n]['width']} | "+' | '.join(f"{R[w][n]['fin']['thick']} / {R[w][n]['fin']['plain']}" if R[w][n].get('fin') else '-' for w in whos)+' |')
    f=[n for n in names if n not in des and R[whos[0]][n]['fin']]; print(f'| {len(f)} drawn shapes, median | | '+' | '.join(f"{S.median(R[w][n]['fin']['thick'] for n in f):.2f} / {S.median(R[w][n]['fin']['plain'] or 0 for n in f):.2f}" for w in whos)+' |')
    print('\nstitches, border stitches, jumps, mm of jumps: '+'; '.join(f"{w} "+', '.join(str(round(sum(R[w][n][k] for n in names))) for k in('stitches','border','jumps','jump_sum')) for w in whos), 'over',len(names),'pictures')
