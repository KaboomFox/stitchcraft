"""The outer edge at a corner: how far the sewn edge lies past the drawn one, along it, within one width of the corner.
notch = the straight sides' level less the lowest place; poke = the highest place less that level (mm). The thread's own
ripple between needle points (0.4 mm apart) is closed first. python3 -I edge.py WHO,WHO [NAME...]"""
import json,sys,statistics as S,os
import numpy as np
sys.path.insert(0,'/home/claude/work/notes/border-corners-work'); import bc
import shapely
from shapely.geometry import Point
K=40
def profile(a,blk,s,c):
    at=np.array(c['at']); w=s['width']; P=bc.painted(s); L=s['line']; n=len(L); k=min(range(n),key=lambda i:np.hypot(L[i][0]-at[0],L[i][1]-at[1]))
    way=lambda p,q:(np.array(q)-p)/np.hypot(*(np.array(q)-p)); d=way(L[k-1],L[k])-way(L[k],L[(k+1)%n]); o=d/np.hypot(*d)
    pts=[]
    for g in getattr(P,'geoms',[P]):
        for r in [g.exterior]+list(g.interiors):
            r=shapely.LineString(r.coords); m=max(8,int(r.length/0.05)); ds=np.arange(m)*r.length/m
            q=shapely.get_coordinates(shapely.line_interpolate_point(r,ds)); t=shapely.get_coordinates(shapely.line_interpolate_point(r,(ds+0.02)%r.length))-q; N=np.c_[t[:,1],-t[:,0]]/np.maximum(np.hypot(*t.T),1e-9)[:,None]
            ins=shapely.contains_xy(P,*(q+N*0.05).T); N[ins]*=-1
            tip=at+o*(w/2); ok=(np.hypot(*(q-tip).T)<=max(w,1.2))&(N@o>0.05)&((q-at)@o>-w)
            pts+=[(*x,*y,z) for x,y,z,b in zip(q,N,ds,ok) if b]
    if len(pts)<10: return None
    pts=np.array(pts); r=w/2+2.5; x0,y0=at-r-w; sz=int(2*(r+w)*K); from_=bc.Image.new('1',(sz,sz),0); dr=bc.ImageDraw.Draw(from_); R=0.2*K
    for i in range(1,len(a)):
        if a[i,2] or a[i,3] not in blk: continue
        p,q=[((v[0]-x0)*K,(v[1]-y0)*K) for v in (a[i-1],a[i])]
        if max(p[0],q[0])<0 or min(p[0],q[0])>sz or max(p[1],q[1])<0 or min(p[1],q[1])>sz: continue
        dr.line([p,q],fill=1,width=int(2*R))
        for e in(p,q): dr.ellipse([e[0]-R,e[1]-R,e[0]+R,e[1]+R],fill=1)
    M=np.array(from_,bool); ts=np.arange(-w*0.6,1.5,0.025); X=pts[:,None,:2]+pts[:,None,2:4]*ts[None,:,None]; I=((X-[x0,y0])*K).astype(int).clip(0,sz-1); C=M[I[...,1],I[...,0]]
    e=np.where(C.any(1),ts[C.shape[1]-1-np.argmax(C[:,::-1],1)],-w*0.6)
    # close the ripple: the highest within a quarter of a millimetre along the edge
    h=5; e2=np.array([e[max(0,i-h):i+h+1].max() for i in range(len(e))]); e3=np.array([e2[max(0,i-h):i+h+1].min() for i in range(len(e2))])
    far=np.hypot(*(pts[:,:2]-(at+o*w/2)).T)>0.55*max(w,1.2); lev=np.median(e3[far]) if far.any() else np.median(e3); i=slice(h,-h)
    return float(lev-e3[i].min()),float(e3[i].max()-lev),float(lev)
def corner_edges(name,who,k=0):
    a,blk,st,size=bc.laid(name,who,k); s=max(st,key=lambda s:s['width']); return [profile(a,blk,s,c) for c in bc.corner_list(s)]
def edges(name,who):
    f=f'{bc.W}/rows/{who}/{name}.edge.json'; o=f'{bc.W}/sewn/{who}/{name}-0.dst'
    if os.path.exists(f) and os.path.exists(o) and os.path.getmtime(f)>max(os.path.getmtime(o),os.path.getmtime(__file__)): return json.load(open(f))
    e=[corner_edges(name,who,k) for k in range(4)]; r=[None if any(x[i] is None for x in e) else [round(float(np.median([x[i][j] for x in e])),2) for j in range(3)] for i in range(len(e[0]))]; json.dump(r,open(f,'w')); return r
if __name__=='__main__':
    whos=sys.argv[1].split(','); D={d['name']:d for d in json.load(open(f'{bc.W}/drawings.json'))}; names=sys.argv[2:] or [n for n in [x for _,x in bc.DESIGN]+list(D) if (D[n]['join'] if n in D else max(bc.strokes(n)[0],key=lambda s:s['width'])['join'])=='round']
    rows=[]
    for n in names:
        R=json.load(open(f'{bc.W}/rows/main/{n}.json'))['corners']
        if not R: continue
        E={w:edges(n,w) for w in whos}
        rows+=[(n,i,c['turn'],c['width'],{w:E[w][i] for w in whos}) for i,c in enumerate(R) if all(E[w][i] for w in whos)]
        if sys.argv[2:]: print(n,*[f"{i} turn {c['turn']:.0f}: "+' '.join(f"{w} {E[w][i]}" for w in whos)+' |' for i,c in enumerate(R)][:4])
    print('\n| turn | width | corners | '+' | '.join(w+' notch median / worst, poke median / worst' for w in whos)+' |\n|'+'---|'*(3+len(whos)))
    for lo,hi in((28,50),(50,70),(70,100),(100,128),(128,181)):
        for wl,wh in((1,2),(2,3.2),(3.2,9)):
            r=[x for x in rows if lo<=x[2]<hi and wl<x[3]<=wh]
            if r: print(f'| {lo}-{hi-1} | {wl}-{wh if wh<9 else 5} | {len(r)} | '+' | '.join(' '.join(f'{S.median(x[4][w][j] for x in r):.2f} / {max(x[4][w][j] for x in r):.2f}'+(',' if j==0 else '') for j in(0,1)) for w in whos)+' |')
    print(f'| all | | {len(rows)} | '+' | '.join(' '.join(f'{S.median(x[4][w][j] for x in rows):.2f} / {max(x[4][w][j] for x in rows):.2f}'+(',' if j==0 else '') for j in(0,1)) for w in whos)+' |')
