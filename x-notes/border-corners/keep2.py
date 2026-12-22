"""Which stitches ACROSS the border differ between v7 and new, for the drawings whose first try is made (miter joins)."""
import json,sys,math
from collections import Counter
import numpy as np
sys.path.insert(0,'/home/claude/work/notes/border-corners-work');import bc
D=json.load(open(f'{bc.W}/drawings.json')); N=['dl7-hex-leaf']+[d['name'] for d in D if d['join']=='miter']; same=[];rest=[]
def across(n,w):
    a,blk,st,size=bc.laid(n,w,0); s=max(st,key=lambda s:s['width']); L=np.array(s['line']); E=np.r_[L[1:],L[:1]] if s['closed'] else L[1:]; L=L[:len(E)]; V=E-L; U=V/np.hypot(*V.T)[:,None]; c=Counter()
    for i in range(1,len(a)):
        if a[i,2] or a[i,3] not in blk: continue
        p,q=a[i-1,:2],a[i,:2]; m=(p+q)/2; t=np.clip(((m-L)*V).sum(1)/(V**2).sum(1),0,1); k=np.argmin(np.hypot(*(L+V*t[:,None]-m).T)); d=q-p; l=np.hypot(*d)
        if l>0.6 and abs(d@U[k])/l<0.7: c[tuple(np.round([*p,*q],1))]+=1
    return c
for n in N:
    A,B=across(n,'v7'),across(n,'new'); d=sum(((A-B)+(B-A)).values())
    (same if d==0 else rest).append((n,d,sum(B.values())))
print('across stitches identical:',len(same),'of',len(N)); print('differ (stitches in one and not the other, of all across):',rest)
