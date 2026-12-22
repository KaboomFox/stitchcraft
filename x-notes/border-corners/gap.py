"""The gap where a closed border's last stitches meet its first, along the column (mm); and from which stitch on new is v7."""
import json,sys,statistics as S
import numpy as np
sys.path.insert(0,'/home/claude/work/notes/border-corners-work');import bc
D={d['name']:d for d in json.load(open(f'{bc.W}/drawings.json'))}; N=[n for _,n in bc.DESIGN]+list(D)
def rec(n,w):
    a,blk,st,size=bc.laid(n,w,0); s=max(st,key=lambda s:s['width']); L=np.array(s['line']); E=np.r_[L[1:],L[:1]] if s['closed'] else L[1:]; L=L[:len(E)]; V=E-L; Q=np.hypot(*V.T); at=np.r_[0,np.cumsum(Q)[:-1]]; r=[]
    band=bc.painted(s).buffer(0.8)
    for i in range(1,len(a)):
        if a[i,2] or a[i,3] not in blk or not bc.shapely.contains_xy(band,*a[i,:2]): continue
        p,q=a[i-1,:2],a[i,:2]; m=(p+q)/2; t=np.clip(((m-L)*V).sum(1)/Q**2,0,1); k=np.argmin(np.hypot(*(L+V*t[:,None]-m).T)); l=np.hypot(*(q-p)); r.append((*np.round([*p,*q],1),at[k]+t[k]*Q[k],l>0.75*s['width'] and abs((q-p)@V[k]/Q[k])/max(l,1e-9)<0.35))
    return r,s,float(Q.sum())
if __name__=='__main__':
    G={'v7':[],'new':[],'main':[],'e3':[]}; late=[]; R={}
    for n in N:
        for w in G:
            r,s,tot=rec(n,w); R[w]=r
            if not s['closed']: continue
            i=next((i for i in range(len(r)-12) if all(x[5] for x in r[i:i+12])),None); j=next((j for j in range(len(r)-1,0,-1) if r[j][5]),None)
            if i is None or j is None: continue
            # the last needle pairs and the first ones on each edge: nearest distance between the 2 sets, edge by edge
            ends=lambda q: [np.array(q[0:2]),np.array(q[2:4])]; first=[p for q in r[i:i+2] for p in ends(q)]; last=[p for q in r[j-1:j+1] for p in ends(q)]
            side=lambda p:bc.shapely.Polygon(s['line']).contains(bc.SP(p)); g=[min((float(np.hypot(*(p-q))) for p in first if side(p)==b for q in last if side(q)==b),default=None) for b in(True,False)]
            if None not in g: G[w].append((round(max(g),2),n))
        A,B=R['v7'],R['new']; k=0
        while k<min(len(A),len(B)) and A[-1-k][:4]==B[-1-k][:4]: k+=1
        i=next((i for i in range(len(B)-12) if all(x[5] for x in B[i:i+12])),0); late.append((n,len(B)-k-i,len(B)))
    for w,g in G.items(): print(w,'closing gap: median',S.median(x for x,_ in g),'over 0.45:',sum(x>.45 for x,_ in g),'of',len(g),sorted(g)[-6:])
    j=lambda n:D[n]['join'] if n in D else ('miter' if n in('dl7-hex-leaf','dp3-rect-bigword','dl3-arc-seal','ql12-seal','dp1-round-stroke') else 'round')
    m=[x for x in late if j(x[0])=='miter']; print('miter drawings:',len(m),'top stitches all as v7:',sum(x[1]<=2 for x in m)); print('  not:',[x for x in m if x[1]>2])
